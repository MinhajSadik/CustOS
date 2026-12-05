#!/bin/sh
set -eu
usage() {
    echo "usage: build-core-macos.sh [release|debug] [host|universal]" >&2
    exit 2
}
root="$(CDPATH= cd -- "$(dirname "$0")/.." && pwd)"
profile="${1:-release}"
architectures="${2:-host}"
case "$profile" in
    release) profile_flag="--release" ;;
    debug) profile_flag="" ;;
    *) usage ;;
esac
case "$architectures" in
    host)
        case "$(uname -m)" in
            arm64) targets="aarch64-apple-darwin" ;;
            x86_64) targets="x86_64-apple-darwin" ;;
            *) echo "Unsupported host architecture $(uname -m)." >&2; exit 1 ;;
        esac
        ;;
    universal) targets="aarch64-apple-darwin x86_64-apple-darwin" ;;
    *) usage ;;
esac
cargo_bin="${CARGO:-}"
if [ -z "$cargo_bin" ]; then
    if command -v cargo >/dev/null 2>&1; then
        cargo_bin="$(command -v cargo)"
    elif [ -x "$HOME/.cargo/bin/cargo" ]; then
        cargo_bin="$HOME/.cargo/bin/cargo"
    else
        echo "cargo was not found. Install Rust with rustup (https://rustup.rs)." >&2
        exit 1
    fi
fi
cargo_dir="$(dirname "$cargo_bin")"
export PATH="$cargo_dir:$PATH"
if command -v cbindgen >/dev/null 2>&1; then
    (cd "$root/crates/custos-ffi" && cbindgen --config cbindgen.toml --crate custos-ffi --output include/custos.h --verify)
else
    echo "cbindgen is not installed, so include/custos.h was not checked against the Rust source." >&2
fi
export MACOSX_DEPLOYMENT_TARGET=26.0
libraries=""
for target in $targets; do
    "$cargo_bin" build --manifest-path "$root/Cargo.toml" -p custos-ffi $profile_flag --target "$target"
    lib="$root/target/$target/$profile/libcustos_ffi.a"
    if [ ! -f "$lib" ]; then
        lib="$(find "$root/target/$target/$profile/build" -path '*/custos-ffi/*/out/libcustos_ffi-*.a' -type f 2>/dev/null | head -n 1 || true)"
    fi
    if [ -z "$lib" ] || [ ! -f "$lib" ]; then
        echo "build-core-macos: static library for $target was not produced." >&2
        exit 1
    fi
    libraries="$libraries $lib"
done
staging="$root/target/macos-core/$profile"
rm -rf "$staging"
mkdir -p "$staging/lib" "$staging/include"
lipo -create $libraries -output "$staging/lib/libcustos_ffi.a"
install -m 644 "$root/crates/custos-ffi/include/custos.h" "$staging/include/custos.h"
install -m 644 "$root/crates/custos-ffi/include/module.modulemap" "$staging/include/module.modulemap"
framework="$root/apps/macos/Frameworks/CustosCoreFFI.xcframework"
rm -rf "$framework"
mkdir -p "$root/apps/macos/Frameworks"
xcodebuild -create-xcframework -library "$staging/lib/libcustos_ffi.a" -headers "$staging/include" -output "$framework" >/dev/null
lipo -info "$staging/lib/libcustos_ffi.a"
echo "$framework"
