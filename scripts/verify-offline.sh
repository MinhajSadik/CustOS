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
for binary in "$app" "$cli"; do
    for architecture in $(lipo -archs "$binary"); do
        found="$(nm -u -arch "$architecture" "$binary" | grep -E '^_(socket|connect|connectx|getaddrinfo|gethostbyname|sendto|bind|listen|accept)$|NSURLSession|URLSession|CFSocket|nw_connection' || true)"
        if [ -n "$found" ]; then
            echo "FAIL $binary ($architecture) imports networking symbols:" >&2
            echo "$found" >&2
            status=1
        else
            echo "ok   $binary ($architecture) imports no networking symbols"
        fi
    done
done
if otool -L "$app" | grep -qiE 'Network.framework|CFNetwork|SystemConfiguration'; then
    echo "FAIL the app links a networking framework" >&2
    status=1
else
    echo "ok   the app links no Network, CFNetwork, or SystemConfiguration framework"
fi
profile='(version 1)(allow default)(deny network* (remote ip))(deny network* (local ip))'
control="$(sandbox-exec -p "$profile" /usr/bin/nc -vz -w 1 127.0.0.1 9 2>&1 || true)"
case "$control" in
    *"Operation not permitted"*) echo "ok   the no-network sandbox profile is enforced on this Mac" ;;
    *) echo "FAIL the no-network sandbox profile was not enforced: $control" >&2; status=1 ;;
esac
if [ -n "$tree" ]; then
    if "$root/scripts/isolated-run.sh" sandbox-exec -p "$profile" "$cli" scan "$tree" --json > /dev/null; then
        echo "ok   a read-only scan of $tree completed with IP networking denied"
    else
        echo "FAIL the scan did not complete with IP networking denied" >&2
        status=1
    fi
fi
exit "$status"
