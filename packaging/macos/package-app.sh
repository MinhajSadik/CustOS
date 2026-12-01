#!/bin/sh
set -eu
root="$(CDPATH= cd -- "$(dirname "$0")/../.." && pwd)"
cd "$root"
swift build -c release --product Custos
bin_dir="$(swift build -c release --show-bin-path)"
app="$root/build/Custos.app"
rm -rf "$app"
mkdir -p "$app/Contents/MacOS"
cp "$bin_dir/Custos" "$app/Contents/MacOS/Custos"
cp "$root/packaging/macos/Info.plist" "$app/Contents/Info.plist"
chmod 755 "$app/Contents/MacOS/Custos"
# Local ad-hoc signature so macOS can launch the bundle. This is not Developer ID signing or notarization.
codesign --force --sign - "$app"
echo "Built $app"
