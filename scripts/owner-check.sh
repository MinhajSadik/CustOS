#!/bin/sh
set -eu
root="$(CDPATH='' cd -- "$(dirname "$0")/.." && pwd)"
app="$root/build/Custos.app/Contents/MacOS/Custos"
if [ ! -x "$app" ]; then
    echo "Build first: ./packaging/macos/package-app.sh" >&2
    exit 2
fi
if pgrep -x Custos > /dev/null; then
    echo "Custos is already running. Quit it, then run this script again." >&2
    exit 2
fi
mkdir -p "$root/build/owner-check"
check="$(mktemp -d "$root/build/owner-check/run.XXXXXX")"
check="$(CDPATH='' cd -- "$check" && pwd -P)"
mkdir -p "$check/grant-me/project/.git" "$check/grant-me/project/node_modules/left-pad" "$check/locked" "$check/state"
: > "$check/grant-me/project/.git/HEAD"
: > "$check/grant-me/project/node_modules/left-pad/index.js"
: > "$check/grant-me/project/.env"
chmod 700 "$check/state"
chmod 000 "$check/locked"
results="$check/results.txt"
: > "$results"
profile='(version 1)(allow default)(deny network* (remote ip) (with send-signal SIGKILL))(deny network* (local ip) (with send-signal SIGKILL))(deny network-outbound (remote unix-socket (path-literal "/private/var/run/mDNSResponder")) (with send-signal SIGKILL))'
killed() {
    sandbox-exec -p "$profile" "$@" > /dev/null 2>&1
    [ "$?" -eq 137 ]
}
if pgrep -x Custos > /dev/null; then
    echo "Custos is already running. Quit it from its menu bar icon, then run this check again." >&2
    exit 1
fi
if killed /usr/bin/nc -z -w 1 127.0.0.1 9 2>/dev/null && killed /usr/bin/nc -z -w 1 custos-offline-check.invalid 80 2>/dev/null; then
    controls=killed
else
    controls=survived
fi
cat <<EOF
Custos owner check

Custos starts with empty settings in $check/state.
Your real Custos settings folder is not used, and the run fails if it
changes. macOS can still save the window position and the last folder
shown in the picker in Custos's own preferences, as on any launch.
Custos runs under a sandbox profile that kills it with status 137 on its
first IP connection, IP bind, or DNS lookup. The folder picker runs in a
separate system process, which the profile does not cover.

The Custos window can open behind this Terminal window. If you do not
see it, click the drive icon in the menu bar, then Open Custos. Do not
open Custos from the Dock, Finder, or Spotlight during the check: that
starts a second Custos that uses your real settings.

Finish with step 9, Quit Custos from the menu bar icon. Ctrl-C stops the
check early: the evidence is still printed, but the remaining steps count
as not done and the questions are skipped.

Do these steps in order:

 1. Overview: click Choose Folder, then Cancel.
    Expected: no folder is added.
 2. Click Choose Folder, press Command-Shift-G, paste the path below, press Return, then click Grant Access.
      $check/grant-me
    Expected: the Folder pop-up shows grant-me.
 3. Click Scan.
    Expected: Coverage says complete. Cleanup lists .env and .git as Protected and node_modules as Review only.
 4. Click Choose Folder, press Command-Shift-G, paste the path below, press Return, select locked, then click Grant Access.
      $check
    Then click Scan.
    Expected: Coverage says Partial and "The granted folder could not be opened (system code 13)."
 5. Settings: click Revoke next to the locked folder.
    Expected: only grant-me is left.
 6. Close the main window with its red close button.
    Expected: Custos keeps running and its drive icon stays in the menu bar.
 7. Click the drive icon in the menu bar, then Scan Selected Folder. Open the menu again.
    Expected: the first line reads "grant-me: visited N entries, complete".
    Click Open Custos. Expected: the main window comes back.
 8. Turn on VoiceOver with Command-F5.
    Cleanup: select node_modules, open Exclude Class, choose "Package and build folders in This Folder".
    Expected: VoiceOver reads "Check Again, button" and "Exclude Class" as a menu button; node_modules leaves the list.
    Settings: move to the Remove button under Class exclusions.
    Expected: VoiceOver reads "Remove class exclusion Package and build folders" followed by the grant-me path.
    Turn VoiceOver off with Command-F5.
 9. Click the drive icon in the menu bar, then Quit Custos.

The script prints the evidence when Custos quits.

EOF
started="$(date '+%Y-%m-%d %H:%M:%S')"
app_status=0
trap ':' INT
CUSTOS_KEEP_HOME=1 "$root/scripts/isolated-run.sh" env CUSTOS_STATE_DIR="$check/state" sandbox-exec -p "$profile" "$app" > "$check/app.log" 2>&1 || app_status=$?
chmod 700 "$check/locked"
status=0
report() {
    echo "$*" | tee -a "$results"
}
fail() {
    report "FAIL $*"
    status=1
}
echo
report "Evidence from $check"
if [ "$controls" = killed ]; then
    report "ok   before the run, the profile killed an IP connection control and a DNS lookup control"
else
    fail "before the run, the profile did not kill the network controls, so it cannot show whether Custos tried to use the network"
fi
case "$app_status" in
    0)
        report "ok   the real Custos settings folder did not change"
        if [ "$controls" = killed ]; then
            report "ok   Custos exited with status 0, so the Custos process made no IP connection, IP bind, or DNS lookup (the folder picker process is not covered)"
        fi ;;
    3) fail "the real Custos settings folder changed during the run" ;;
    130)
        report "ok   the real Custos settings folder did not change"
        fail "Custos was stopped with Ctrl-C instead of Quit Custos, so the check ended early" ;;
    137) fail "Custos was killed because it attempted network access" ;;
    *) fail "Custos exited with status $app_status (see $check/app.log)" ;;
esac
lifecycle="$(/usr/bin/log show --style compact --predicate 'subsystem == "local.custos.macos"' --start "$started" 2>/dev/null | grep 'lifecycle' || true)"
if [ -n "$lifecycle" ]; then
    report "Lifecycle log:"
    printf '%s\n' "$lifecycle" | sed 's/^/     /' | tee -a "$results"
    if printf '%s\n' "$lifecycle" | grep -q 'quit outcome=timedOutWithWorkersStillRunning'; then
        fail "Custos quit while a scan worker was still running"
    fi
    if printf '%s\n' "$lifecycle" | grep -q 'will terminate outstandingScanJobs=0'; then
        report "ok   Custos terminated with no scan worker outstanding"
    else
        fail "the log has no termination line with zero outstanding scan workers"
    fi
else
    fail "no lifecycle lines were logged"
fi
db="$check/state/custos.sqlite3"
if [ ! -f "$db" ]; then
    fail "Custos wrote no settings database"
    exit 1
fi
relative() {
    sed "s|$check/||g"
}
grants="$(sqlite3 -readonly "$db" "SELECT path FROM grants ORDER BY id;" | relative)"
classes="$(sqlite3 -readonly "$db" "SELECT c.kind || ' in ' || coalesce(g.path, 'all folders') FROM class_exclusions c LEFT JOIN grants g ON g.id = c.grant_id ORDER BY c.id;" | relative)"
activity="$(sqlite3 -readonly "$db" "SELECT kind || ' ' || root_path FROM activity ORDER BY id;" | relative)"
report "Granted folders: $(printf '%s' "$grants" | tr '\n' ' ')"
report "Class exclusions: $(printf '%s' "$classes" | tr '\n' ' ')"
report "Activity, oldest first:"
printf '%s\n' "$activity" | sed 's/^/     /' | tee -a "$results"
expect() {
    if [ "$2" = "$3" ]; then
        report "ok   $1"
    else
        fail "$1: expected [$3], found [$2]"
    fi
}
expect "steps 1 and 2: the cancelled picker added nothing and two folders were granted" "$(printf '%s\n' "$activity" | grep -c '^grantAdded ' || true)" "2"
expect "step 5: only grant-me is still granted" "$grants" "grant-me"
expect "step 5: the locked folder was revoked" "$(printf '%s\n' "$activity" | grep -c '^grantRevoked locked$' || true)" "1"
expect "steps 3, 4 and 7: three scans finished" "$(printf '%s\n' "$activity" | grep -c '^scanFinished ' || true)" "3"
expect "step 8: the class exclusion is scoped to grant-me" "$classes" "packageOrBuildDirectory in grant-me"
ask() {
    printf '%s [y/n] ' "$1"
    answer=""
    read -r answer < /dev/tty || answer=""
    case "$answer" in
        y|Y|yes) report "ok   owner confirmed: $1" ;;
        *) fail "owner did not confirm: $1" ;;
    esac
}
if [ "$app_status" -eq 130 ]; then
    report "Questions skipped because the check was stopped early. Run ./scripts/owner-check.sh again and finish with Quit Custos."
elif [ -t 1 ] && [ -r /dev/tty ]; then
    ask "Step 1: did cancelling the folder picker leave the folder list unchanged?"
    ask "Step 4: did Overview show Partial and system code 13 for the locked folder?"
    ask "Step 6: did Custos keep running with its menu bar icon after the window closed?"
    ask "Step 7: did the menu read grant-me, visited N entries, complete, and did Open Custos bring the window back?"
    ask "Step 8: did VoiceOver read Check Again, Exclude Class, and the Remove class exclusion label?"
fi
report "Results saved in $results"
exit "$status"
