#!/bin/sh
set -eu
root="$(CDPATH= cd -- "$(dirname "$0")/../.." && pwd)"
architectures="${1:-universal}"
"$root/scripts/build-core-macos.sh" release "$architectures"
package="$root/apps/macos"
case "$architectures" in
    universal) swift_arch="--arch arm64 --arch x86_64" ;;
    host) swift_arch="" ;;
    *) echo "usage: package-app.sh [universal|host]" >&2; exit 2 ;;
esac
swift build --package-path "$package" -c release --product Custos $swift_arch
bin_dir="$(swift build --package-path "$package" -c release $swift_arch --show-bin-path)"
app="$root/build/Custos.app"
rm -rf "$app"
mkdir -p "$app/Contents/MacOS"
install -m 755 "$bin_dir/Custos" "$app/Contents/MacOS/Custos"
install -m 644 "$root/packaging/macos/Info.plist" "$app/Contents/Info.plist"
codesign --force --sign - "$app"
lipo -info "$app/Contents/MacOS/Custos"
echo "Built $app"
