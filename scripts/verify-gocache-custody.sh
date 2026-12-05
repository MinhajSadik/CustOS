#!/bin/sh
set -eu
root="$(CDPATH='' cd -- "$(dirname "$0")/.." && pwd)"
consent_value='I-AUTHORIZE-LIVE-GOCACHE-MOVE'
mode="${1:-controlled}"

usage() {
    cat <<EOF
Usage: $0 [controlled|live-help]

controlled (default)
  Builds a disposable GOCACHE with go, ages one trim-eligible entry,
  then runs custos scan / move / custody / restore against that tree.
  Never touches ~/Library/Caches/go-build or any live GOCACHE.

live-help
  Prints the owner-gated procedure for a live GOCACHE verification.
  Does not move anything. Live verification stays deferred until the
  owner sets CUSTOS_OWNER_LIVE_GOCACHE_CONSENT=$consent_value and
  records a new decision; this script still refuses to run that path
  by itself.
EOF
}

die() {
    echo "$*" >&2
    exit 2
}

need() {
    command -v "$1" >/dev/null 2>&1 || die "Missing required command: $1"
}

case "$mode" in
    -h|--help|help)
        usage
        exit 0
        ;;
    controlled)
        ;;
    live-help)
        cat <<EOF
Live owner GOCACHE verification (deferred)

This procedure is intentionally separate from the default controlled
fixture path. It must not run without explicit owner consent in the
current session.

Required consent environment (exact value):
  CUSTOS_OWNER_LIVE_GOCACHE_CONSENT=$consent_value

Even with that value set, this script does not perform a live move.
Record a new requirements decision only after a person authorizes and
executes the live steps outside this default path. Until then,
DEC-SAFE-003 keeps live owner GOCACHE moves deferred.

Suggested person-driven steps after consent is given in-session:
  1. Resolve the live cache with: go env GOCACHE
  2. Confirm the path is the intended cache, not a disposable fixture.
  3. Grant that folder to an isolated Custos state directory.
  4. Scan, move one currently eligible trim entry, list custody, restore.
  5. Confirm go build still works against the same GOCACHE.
  6. Update docs/requirements.md with evidence; do not claim success
     from the controlled fixture path alone.
EOF
        exit 0
        ;;
    live)
        if [ "${CUSTOS_OWNER_LIVE_GOCACHE_CONSENT-}" = "$consent_value" ]; then
            die "Consent is present, but this script still refuses a live GOCACHE move. Use '$0 live-help' and run the person-driven steps only after an in-session owner decision."
        fi
        die "Live GOCACHE moves are deferred. Default path is '$0 controlled'. See '$0 live-help'."
        ;;
    *)
        usage >&2
        exit 2
        ;;
esac

need go
need cargo
need /usr/bin/touch

work="$(mktemp -d "${TMPDIR:-/tmp}/custos-gocache-verify.XXXXXX")"
cleanup() {
    rm -rf "$work"
}
trap cleanup EXIT

tree="$work/tree"
cache="$tree/go-build"
src="$work/src"
state="$work/state"
mkdir -p "$cache" "$src" "$state"

cat >"$src/go.mod" <<'EOF'
module custos.test/gocacheverify

go 1.22
EOF
cat >"$src/main.go" <<'EOF'
package main

func main() {}
EOF

echo "Building disposable GOCACHE at $cache"
(
    CDPATH='' cd -- "$src"
    GOCACHE="$cache" GOENV=off GOPROXY=off go build -o out
)

entry=""
for index in $(seq 0 255); do
    hex="$(printf '%02x' "$index")"
    dir="$cache/$hex"
    [ -d "$dir" ] || continue
    for path in "$dir"/*; do
        [ -e "$path" ] || continue
        [ -f "$path" ] || continue
        name="$(basename "$path")"
        case "$name" in
            ????????????????????????????????????????????????????????????????-a|????????????????????????????????????????????????????????????????-d)
                entry="$path"
                break
                ;;
        esac
    done
    [ -n "$entry" ] && break
done
[ -n "$entry" ] || die "No go-build cache entry appeared under $cache"

/usr/bin/touch -t 202001010000 "$entry"
echo "Aged trim-eligible entry: $entry"

echo "Building custos-cli"
(
    CDPATH='' cd -- "$root"
    cargo build -q -p custos-cli
)
cli="$root/target/debug/custos"
[ -x "$cli" ] || die "custos binary missing at $cli"

run_cli() {
    CUSTOS_TEST_ISOLATION=1 "$cli" --state-dir "$state" "$@"
}

echo "Scanning disposable tree that contains go-build"
run_cli scan "$tree" >/dev/null
echo "Moving eligible entries"
moved_json="$(run_cli move --json)"
echo "$moved_json" | grep -q '"status":"moved"' || die "Expected a moved outcome: $moved_json"
echo "Listing custody"
custody_json="$(run_cli custody --json)"
echo "$custody_json" | grep -q '"state":"custodyConfirmed"' || die "Expected a held custody item after move"
echo "Restoring custody"
restored_move="$(run_cli restore --json)"
echo "$restored_move" | grep -q '"status":"restored"' || die "Expected restored outcome: $restored_move"

echo "Rebuilding against the same disposable GOCACHE"
(
    CDPATH='' cd -- "$src"
    GOCACHE="$cache" GOENV=off GOPROXY=off go build -o out2
)
[ -f "$src/out2" ] || die "go build after restore did not produce out2"

echo "ok   controlled GOCACHE custody move/restore passed"
echo "note live owner GOCACHE verification remains deferred (see $0 live-help)"
