#!/bin/sh
set -eu
root="$(CDPATH='' cd -- "$(dirname "$0")/.." && pwd)"
app="$root/build/Custos.app/Contents/MacOS/Custos"
cli="$root/target/release/custos"
launch=0
observe=0
while [ "$#" -gt 0 ]; do
    case "$1" in
        --launch) launch=1; shift ;;
        --observe) observe=1; shift ;;
        -h|--help)
            cat <<'EOF'
usage: verify-offline-ui.sh [--launch] [--observe]

Seeds disposable grants through the CLI under the attempt-detection
sandbox (no NSOpenPanel). Prints UI-flow steps that stay reachable
without the system folder picker, then optionally launches the packaged
app with that seeded state under the same kill profile.

  --observe  sample nettop (connection detail, not -P) and poll lsof
             for IP sockets during CLI seed scans. With --launch, also
             observe the Custos app process until it quits.
  --launch   start the packaged app and wait until it quits

Does not claim VoiceOver, Menu Bar item click, NSOpenPanel grant/revoke,
packet capture, or a clean account with networking disabled. Those stay
unverified under DEC-PROD-011 or need owner/hardware steps.

Build first: ./packaging/macos/package-app.sh
             cargo build --release -p custos-cli
EOF
            exit 0
            ;;
        *)
            echo "unknown argument: $1 (try --help)" >&2
            exit 2
            ;;
    esac
done
if [ ! -x "$app" ] || [ ! -x "$cli" ]; then
    echo "Build first: ./packaging/macos/package-app.sh and cargo build --release -p custos-cli" >&2
    exit 2
fi
if [ "$launch" -eq 1 ] && pgrep -x Custos > /dev/null; then
    echo "Custos is already running. Quit it, then run this script again." >&2
    exit 2
fi
mkdir -p "$root/build/offline-ui"
work="$(mktemp -d "$root/build/offline-ui/run.XXXXXX")"
work="$(CDPATH='' cd -- "$work" && pwd -P)"
mkdir -p "$work/grant-me/project/.git" "$work/grant-me/project/node_modules/left-pad" "$work/locked" "$work/state" "$work/observe-cli" "$work/observe-app"
: > "$work/grant-me/project/.git/HEAD"
: > "$work/grant-me/project/node_modules/left-pad/index.js"
: > "$work/grant-me/project/.env"
chmod 700 "$work/state"
chmod 000 "$work/locked"
attempt_profile='(version 1)(allow default)(deny network* (remote ip) (with send-signal SIGKILL))(deny network* (local ip) (with send-signal SIGKILL))(deny network-outbound (remote unix-socket (path-literal "/private/var/run/mDNSResponder")) (with send-signal SIGKILL))'
killed() {
    sandbox-exec -p "$attempt_profile" "$@" > /dev/null 2>&1
    [ "$?" -eq 137 ]
}
status=0
fail() {
    echo "FAIL $*" >&2
    status=1
}
start_process_observe() {
    procname="$1"
    evid="$2"
    mode="${3:-fixed}"
    samples="${4:-6}"
    : > "$evid/nettop.log"
    : > "$evid/lsof.log"
    : > "$evid/lsof-seen.log"
    if ! command -v nettop > /dev/null 2>&1; then
        echo "FAIL nettop is not on PATH" >&2
        return 1
    fi
    : > "$evid/observe.running"
    (
        while [ -f "$evid/observe.running" ]; do
            for pid in $(pgrep -x "$procname" 2>/dev/null || true); do
                printf 'pid=%s at=%s\n' "$pid" "$(date '+%Y-%m-%dT%H:%M:%S')" >> "$evid/lsof-seen.log"
                hits="$(lsof -a -p "$pid" -iTCP -iUDP -n -P 2>/dev/null || true)"
                if [ -n "$hits" ]; then
                    printf '%s\n' "$hits" >> "$evid/lsof.log"
                fi
            done
            sleep 0.05
        done
    ) &
    echo $! > "$evid/lsof-poller.pid"
    if [ "$mode" = "loop" ]; then
        (
            while [ -f "$evid/observe.running" ]; do
                nettop -p "$procname" -L 1 -n -s 1 >> "$evid/nettop.log" 2>&1 || true
            done
        ) &
        echo $! > "$evid/nettop.pid"
        echo "ok   observing process name $procname (nettop -L 1 loop + lsof) → $evid" >&2
    else
        nettop -p "$procname" -L "$samples" -n -s 1 > "$evid/nettop.log" 2>&1 &
        echo $! > "$evid/nettop.pid"
        echo "ok   observing process name $procname (nettop -L $samples + lsof) → $evid" >&2
    fi
}
stop_process_observe() {
    evid="$1"
    rm -f "$evid/observe.running"
    if [ -f "$evid/nettop.pid" ]; then
        wait "$(cat "$evid/nettop.pid")" 2>/dev/null || true
        kill "$(cat "$evid/nettop.pid")" 2>/dev/null || true
        wait "$(cat "$evid/nettop.pid")" 2>/dev/null || true
        rm -f "$evid/nettop.pid"
    fi
    if [ -f "$evid/lsof-poller.pid" ]; then
        kill "$(cat "$evid/lsof-poller.pid")" 2>/dev/null || true
        wait "$(cat "$evid/lsof-poller.pid")" 2>/dev/null || true
        rm -f "$evid/lsof-poller.pid"
    fi
}
judge_process_observe() {
    evid="$1"
    label="$2"
    if [ -s "$evid/lsof.log" ]; then
        fail "$label: lsof recorded IP sockets (see $evid/lsof.log)"
    elif [ -s "$evid/lsof-seen.log" ]; then
        seen_count="$(wc -l < "$evid/lsof-seen.log" | tr -d ' ')"
        echo "ok   $label: lsof poll saw the process on $seen_count sample(s) with no IP sockets"
    else
        echo "note  $label: lsof poll never saw a live pid (work may have been shorter than the poll window); kill-profile exit remains the attempt proof"
    fi
    if [ ! -s "$evid/nettop.log" ]; then
        echo "note  $label: nettop wrote no sample (short-lived process vs 1s interval); rely on lsof + kill-profile"
    elif grep -E 'tcp4|tcp6|udp4|udp6' "$evid/nettop.log" > /dev/null 2>&1; then
        fail "$label: nettop recorded IP traffic rows (see $evid/nettop.log)"
    else
        echo "ok   $label: nettop showed no tcp/udp connection rows"
    fi
    if [ ! -s "$evid/lsof-seen.log" ] && [ ! -s "$evid/nettop.log" ]; then
        fail "$label: neither lsof nor nettop captured a sample"
    fi
}
if ! killed /usr/bin/nc -z -w 1 127.0.0.1 9 || ! killed /usr/bin/nc -z -w 1 custos-offline-check.invalid 80; then
    fail "the attempt-detection profile did not kill the network controls, so it proves nothing on this Mac"
    chmod 700 "$work/locked" 2>/dev/null || true
    exit 1
fi
echo "ok   the attempt-detection profile kills a process on its first IP connection or DNS lookup"
if [ "$observe" -eq 1 ]; then
    start_process_observe custos "$work/observe-cli" fixed 6 || fail "could not start CLI observation"
    sleep 0.2
fi
seed_one() {
    path="$1"
    label="$2"
    seed_status=0
    CUSTOS_STATE_DIR="$work/state" CUSTOS_TEST_ISOLATION=1 \
        sandbox-exec -p "$attempt_profile" "$cli" scan "$path" --json > "$work/seed-$label.json" 2>"$work/seed-$label.err" || seed_status=$?
    case "$seed_status" in
        0) echo "ok   seeded grant via CLI scan of $label with no IP connection, IP bind, or DNS lookup" ;;
        137) fail "CLI seed of $label attempted network access and was killed" ;;
        *) fail "CLI seed of $label exited with status $seed_status (see $work/seed-$label.err)" ;;
    esac
}
seed_one "$work/grant-me" grant-me
chmod 755 "$work/locked"
seed_one "$work/locked" locked
chmod 000 "$work/locked"
if [ "$observe" -eq 1 ]; then
    i=0
    while [ "$i" -lt 30 ] && [ -f "$work/observe-cli/nettop.pid" ] && kill -0 "$(cat "$work/observe-cli/nettop.pid")" 2>/dev/null; do
        CUSTOS_STATE_DIR="$work/state" CUSTOS_TEST_ISOLATION=1 \
            sandbox-exec -p "$attempt_profile" "$cli" scan "$work/grant-me" --json > /dev/null || true
        i=$((i + 1))
    done
    stop_process_observe "$work/observe-cli"
    judge_process_observe "$work/observe-cli" "CLI seed observe"
fi
db="$work/state/custos.sqlite3"
if [ ! -f "$db" ]; then
    fail "CLI seed wrote no settings database"
    chmod 700 "$work/locked" 2>/dev/null || true
    exit 1
fi
grants="$(sqlite3 -readonly "$db" "SELECT path FROM grants ORDER BY id;" | sed "s|$work/||g")"
grant_count="$(sqlite3 -readonly "$db" "SELECT count(*) FROM grants;")"
if [ "$grant_count" -lt 2 ]; then
    fail "expected two seeded grants, found $grant_count"
fi
echo "Seeded grants: $(printf '%s' "$grants" | tr '\n' ' ')"
echo "note  locked was scanned while readable, then set to mode 000 so Overview/Cleanup can show Partial (system code 13) after Check Again or a rescan"
cat <<EOF

UI flows under network-kill without NSOpenPanel
===============================================

State directory: $work/state
Disposable folders: $work/grant-me and $work/locked (mode 000)

Already done by this script (CLI under the kill profile):
  - grant both folders
  - metadata scan of each
$([ "$observe" -eq 1 ] && printf '%s\n' "  - nettop + lsof observation during those CLI scans (see $work/observe-cli)")

Remaining window/app-menu flows that do not need the system folder picker
(drive through Accessibility or by hand; keep the kill profile on the
Custos process):

  1. Overview: confirm both folders appear. Select locked and Check Again
     (or Scan); Coverage should become Partial with system code 13 because
     the folder is now mode 000.
  2. Cleanup on grant-me: Exclude Class › Package and build folders in
     This Folder; confirm node_modules leaves the preview without a rescan.
  3. Settings: Revoke the locked folder; confirm only grant-me remains and
     the class exclusion for grant-me is kept.
  4. Close the main window with the red close button; confirm the process
     stays up (Menu Bar extra still present).
  5. Reopen from Window › Custos (not the Menu Bar item click, which stays
     unverified under DEC-PROD-011); confirm the same pane and results.
  6. Start Scan Selected Folder, then Quit Custos from the app menu while
     the scan runs; confirm lifecycle log shows workersFinished or an
     honest time-out, never a silent loss.

Optional per-process observation while those steps run:

  ./scripts/verify-offline-ui.sh --launch --observe
  # or, after noting the Custos pid:
  nettop -p Custos -L 1 -n -s 1

A clean exit under the kill profile means the Custos process made no IP
connection, IP bind, or DNS lookup. XPC helpers such as the open panel
run outside the profile and are not covered.

Cannot automate here (DEC-PROD-011 / owner or hardware)
-------------------------------------------------------
  - NSOpenPanel Choose Folder grant and revoke (RA-7 person pass)
  - Menu Bar extra click (RA-11 person pass)
  - VoiceOver walkthrough (RA-3 person pass)
  - Packet capture on a clean account with networking disabled
  - Owner-check interactive confirmations

Those claims must not be stated as verified or release-ready.

EOF
if [ "$launch" -eq 0 ]; then
    echo "Seed kept at $work (state and folders). Re-run with --launch to start the app under the kill profile."
    echo "When finished, chmod 700 \"$work/locked\" and remove \"$work\" if you no longer need it."
    exit "$status"
fi
echo "Starting Custos under the attempt-detection profile with seeded state."
echo "Finish with Quit Custos. Ctrl-C stops the wait early."
echo "Window may open behind Terminal; use Window › Custos if needed."
echo "Do not open Custos from Dock, Finder, or Spotlight during this run."
started="$(date '+%Y-%m-%d %H:%M:%S')"
app_status=0
trap ':' INT
if [ "$observe" -eq 1 ]; then
    start_process_observe Custos "$work/observe-app" loop || fail "could not start app observation"
fi
(
    i=0
    while [ "$i" -lt 100 ]; do
        pid="$(pgrep -x Custos 2>/dev/null || true)"
        if [ -n "$pid" ]; then
            echo "ok   Custos pid $pid under kill profile" >&2
            exit 0
        fi
        sleep 0.1
        i=$((i + 1))
    done
    exit 1
) &
watcher=$!
CUSTOS_KEEP_HOME=1 "$root/scripts/isolated-run.sh" env CUSTOS_STATE_DIR="$work/state" sandbox-exec -p "$attempt_profile" "$app" > "$work/app.log" 2>&1 || app_status=$?
if [ "$observe" -eq 1 ]; then
    stop_process_observe "$work/observe-app"
fi
wait "$watcher" 2>/dev/null || true
chmod 700 "$work/locked" 2>/dev/null || true
case "$app_status" in
    0)
        echo "ok   the real Custos settings folder did not change"
        echo "ok   Custos exited with status 0 under the kill profile (no IP connection, IP bind, or DNS lookup by the Custos process)"
        ;;
    3) fail "the real Custos settings folder changed during the run" ;;
    130)
        echo "ok   the real Custos settings folder did not change"
        fail "Custos was stopped with Ctrl-C instead of Quit Custos"
        ;;
    137) fail "Custos was killed because it attempted network access" ;;
    *) fail "Custos exited with status $app_status (see $work/app.log)" ;;
esac
lifecycle="$(/usr/bin/log show --style compact --predicate 'subsystem == "local.custos.macos"' --start "$started" 2>/dev/null | grep 'lifecycle' || true)"
if [ -n "$lifecycle" ]; then
    echo "Lifecycle log:"
    printf '%s\n' "$lifecycle" | sed 's/^/     /'
else
    echo "note  no lifecycle lines in the unified log for this window (UI steps may not have run)"
fi
if [ "$observe" -eq 1 ]; then
    judge_process_observe "$work/observe-app" "app observe"
fi
echo "Evidence kept at $work"
exit "$status"
