#!/bin/sh
set -eu
root="$(CDPATH='' cd -- "$(dirname "$0")/.." && pwd)"
app="$root/build/Custos.app/Contents/MacOS/Custos"
cli="$root/target/release/custos"
tree=""
guide=0
observe=0
while [ "$#" -gt 0 ]; do
    case "$1" in
        -h|--help)
            cat <<'EOF'
usage: verify-offline.sh [TREE]
       verify-offline.sh --observe TREE
       verify-offline.sh --guide

Checks that the packaged app and release CLI import no networking
symbols, link no networking framework, and that the no-network and
attempt-detection sandbox profiles are enforced on this Mac. When TREE
is given, runs a CLI scan under both profiles.

  --observe TREE
           During the attempt-detection CLI scan of TREE, sample
           nettop (by process name, connection detail, not -P) and
           poll lsof for IP sockets on matching pids. Non-interactive.
           Writes evidence under build/offline-ui/.

  --guide  print RA-1 UI-flow guidance under network-kill without
           NSOpenPanel, and what still cannot be automated
           (DEC-PROD-011). Does not run the binary checks.

For seeded-grant UI flows and optional app launch / observation:

  ./scripts/verify-offline-ui.sh
  ./scripts/verify-offline-ui.sh --observe
  ./scripts/verify-offline-ui.sh --launch
  ./scripts/verify-offline-ui.sh --launch --observe

Build first: ./packaging/macos/package-app.sh
             cargo build --release -p custos-cli
EOF
            exit 0
            ;;
        --guide) guide=1; shift ;;
        --observe)
            observe=1
            shift
            if [ "$#" -eq 0 ] || [ "${1#-}" != "$1" ]; then
                echo "usage: verify-offline.sh --observe TREE" >&2
                exit 2
            fi
            tree="$1"
            shift
            ;;
        --*)
            echo "unknown option: $1 (try --help)" >&2
            exit 2
            ;;
        *)
            if [ -n "$tree" ]; then
                echo "usage: verify-offline.sh [TREE]" >&2
                exit 2
            fi
            tree="$1"
            shift
            ;;
    esac
done
print_guide() {
    cat <<'EOF'
RA-1 offline / network-kill guidance
====================================

Automated today (./scripts/verify-offline.sh [TREE]):
  - No networking imports in any architecture of the app or CLI
  - App links no Network / CFNetwork / SystemConfiguration framework
  - No-network sandbox profile is enforced on this Mac
  - CLI scan of TREE completes with IP networking denied
  - Attempt-detection profile kills IP connection and DNS controls
  - CLI scan under that profile exits 0 (no attempt)

Non-interactive per-process observation:
  ./scripts/verify-offline.sh --observe TREE
  ./scripts/verify-offline-ui.sh --observe
  - Samples nettop by process name without -P (connection rows visible)
  - Polls lsof -iTCP/-iUDP on matching pids during the CLI work
  - Does not require NSOpenPanel, Accessibility, or a person Quit
  - Packet capture (tcpdump/BPF) still needs elevated privileges

Seeded UI path without NSOpenPanel (./scripts/verify-offline-ui.sh):
  - CLI seeds grants and scans under the kill profile
  - Prints window/app-menu steps: Partial locked folder, class
    exclusion, revoke, close window, reopen from Window menu, quit
    during scan
  - Optional --launch starts the packaged app on that seeded state
    under the kill profile (person Quit, or Ctrl-C)
  - Optional --observe samples during CLI seed; with --launch also
    samples the Custos app process until it quits

Already evidenced earlier (section 28): packaged-app sessions under the
kill profile with seeded grants, driven through the window, app menu,
and accessibility interface (scan, class exclusion, denied folder,
revoke, quit during a scan). System Menu Bar item and open panel were
not reachable by that tooling.

Cannot automate / not claimed (DEC-PROD-011 and related):
  - NSOpenPanel Choose Folder grant and revoke (RA-7 person pass)
  - Menu Bar extra click (RA-11 person pass)
  - VoiceOver walkthrough (RA-3 person pass)
  - Packet capture on a clean account with networking disabled
  - Owner-check interactive confirmations
  - Cold-cache RA-10 / reference hardware

Those person-driven and clean-account claims stay unverified. They do
not block further engineering. Do not state them as verified or
release-ready.

A kill-profile exit 0 proves no IP connection, bind, or DNS lookup by
the Custos process. XPC helpers such as the open panel run outside the
profile. Packet capture remains a separate, unrun claim without sudo.
EOF
}
if [ "$guide" -eq 1 ]; then
    print_guide
    exit 0
fi
if [ ! -x "$app" ] || [ ! -x "$cli" ]; then
    echo "Build first: ./packaging/macos/package-app.sh and cargo build --release -p custos-cli" >&2
    exit 2
fi
if [ "$observe" -eq 1 ] && [ -z "$tree" ]; then
    echo "usage: verify-offline.sh --observe TREE" >&2
    exit 2
fi
status=0
fail() {
    echo "FAIL $*" >&2
    status=1
}
network_symbols='^_(socket|connect|connectx|getaddrinfo|gethostbyname|sendto|bind|listen|accept)$|NSURLSession|URLSession|CFSocket|nw_connection'
for binary in "$app" "$cli"; do
    if ! architectures="$(lipo -archs "$binary")" || [ -z "$architectures" ]; then
        fail "lipo could not list the architectures of $binary"
        continue
    fi
    for architecture in $architectures; do
        if ! symbols="$(nm -u -arch "$architecture" "$binary")"; then
            fail "nm could not read the imports of $binary ($architecture)"
            continue
        fi
        if [ -z "$symbols" ]; then
            fail "nm listed no imports for $binary ($architecture), so the check proves nothing"
            continue
        fi
        found="$(printf '%s\n' "$symbols" | grep -E "$network_symbols" || true)"
        if [ -n "$found" ]; then
            fail "$binary ($architecture) imports networking symbols:"
            echo "$found" >&2
        else
            echo "ok   $binary ($architecture) imports no networking symbols"
        fi
    done
done
if ! libraries="$(otool -L "$app")" || [ -z "$libraries" ]; then
    fail "otool could not list the libraries the app links"
elif printf '%s\n' "$libraries" | grep -qiE 'Network.framework|CFNetwork|SystemConfiguration'; then
    fail "the app links a networking framework"
else
    echo "ok   the app links no Network, CFNetwork, or SystemConfiguration framework"
fi
profile='(version 1)(allow default)(deny network* (remote ip))(deny network* (local ip))'
baseline="$(/usr/bin/nc -vz -w 1 127.0.0.1 9 2>&1 || true)"
control="$(sandbox-exec -p "$profile" /usr/bin/nc -vz -w 1 127.0.0.1 9 2>&1 || true)"
case "$baseline" in
    *"Operation not permitted"*)
        fail "networking is already blocked without the profile, so the control proves nothing: $baseline" ;;
    *)
        case "$control" in
            *sandbox*) fail "sandbox-exec could not apply the profile: $control" ;;
            "nc: connect"*"Operation not permitted"*) echo "ok   the no-network sandbox profile is enforced on this Mac" ;;
            *) fail "the no-network sandbox profile was not enforced: $control" ;;
        esac ;;
esac
if [ -n "$tree" ]; then
    if "$root/scripts/isolated-run.sh" sandbox-exec -p "$profile" "$cli" scan "$tree" --json > /dev/null; then
        echo "ok   a read-only scan of $tree completed with IP networking denied"
    else
        fail "the scan did not complete with IP networking denied, or the folder could not be scanned"
    fi
fi
attempt_profile='(version 1)(allow default)(deny network* (remote ip) (with send-signal SIGKILL))(deny network* (local ip) (with send-signal SIGKILL))(deny network-outbound (remote unix-socket (path-literal "/private/var/run/mDNSResponder")) (with send-signal SIGKILL))'
killed() {
    sandbox-exec -p "$attempt_profile" "$@" > /dev/null 2>&1
    [ "$?" -eq 137 ]
}
start_process_observe() {
    procname="$1"
    evid="$2"
    samples="${3:-6}"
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
    nettop -p "$procname" -L "$samples" -n -s 1 > "$evid/nettop.log" 2>&1 &
    echo $! > "$evid/nettop.pid"
    echo "ok   observing process name $procname (nettop -L $samples + lsof) → $evid" >&2
}
stop_process_observe() {
    evid="$1"
    rm -f "$evid/observe.running"
    if [ -f "$evid/nettop.pid" ]; then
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
        echo "note  $label: lsof poll never saw a live pid (scan may have been shorter than the poll window); kill-profile exit remains the attempt proof"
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
if killed /usr/bin/nc -z -w 1 127.0.0.1 9 && killed /usr/bin/nc -z -w 1 custos-offline-check.invalid 80; then
    echo "ok   the attempt-detection profile kills a process on its first IP connection or DNS lookup"
    if [ -n "$tree" ]; then
        evid=""
        if [ "$observe" -eq 1 ]; then
            mkdir -p "$root/build/offline-ui"
            evid="$(mktemp -d "$root/build/offline-ui/observe-cli.XXXXXX")"
            evid="$(CDPATH='' cd -- "$evid" && pwd -P)"
            start_process_observe custos "$evid" || fail "could not start process observation"
            sleep 0.2
        fi
        attempt_status=0
        if [ "$observe" -eq 1 ]; then
            i=0
            while [ "$i" -lt 40 ]; do
                "$root/scripts/isolated-run.sh" sandbox-exec -p "$attempt_profile" "$cli" scan "$tree" --json > /dev/null || attempt_status=$?
                if [ "$attempt_status" -ne 0 ]; then
                    break
                fi
                i=$((i + 1))
            done
            stop_process_observe "$evid"
        else
            "$root/scripts/isolated-run.sh" sandbox-exec -p "$attempt_profile" "$cli" scan "$tree" --json > /dev/null || attempt_status=$?
        fi
        case "$attempt_status" in
            0) echo "ok   the scan of $tree made no IP connection, IP bind, or DNS lookup (any attempt would have killed it)" ;;
            137) fail "the scan attempted network access and was killed" ;;
            *) fail "the scan under the attempt-detection profile exited with status $attempt_status" ;;
        esac
        if [ "$observe" -eq 1 ] && [ -n "$evid" ]; then
            printf '%s\n' "$tree" > "$evid/tree.txt"
            date '+%Y-%m-%dT%H:%M:%S%z' > "$evid/finished-at.txt"
            judge_process_observe "$evid" "CLI observe"
            echo "Evidence kept at $evid"
        fi
    fi
else
    fail "the attempt-detection profile did not kill the network controls, so it proves nothing on this Mac"
fi
echo
echo "RA-1 coverage note: binary and CLI-scan checks above. For seeded UI"
echo "flows without NSOpenPanel, run: ./scripts/verify-offline-ui.sh"
echo "For the full gap list (DEC-PROD-011), run: ./scripts/verify-offline.sh --guide"
exit "$status"
