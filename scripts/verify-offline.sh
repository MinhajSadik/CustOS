#!/bin/sh
set -eu
root="$(CDPATH= cd -- "$(dirname "$0")/.." && pwd)"
app="$root/build/Custos.app/Contents/MacOS/Custos"
cli="$root/target/release/custos"
tree="${1:-}"
if [ ! -x "$app" ] || [ ! -x "$cli" ]; then
    echo "Build first: ./packaging/macos/package-app.sh and cargo build --release -p custos-cli" >&2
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
exit "$status"
