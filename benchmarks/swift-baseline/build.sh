#!/bin/sh
set -eu
if [ "$#" -ne 2 ]; then
    echo "usage: build.sh SWIFT_SOURCES_DIR OUTPUT_DIR" >&2
    echo "SWIFT_SOURCES_DIR is the Sources folder of commit 006f3c1." >&2
    exit 2
fi
sources="$(CDPATH= cd -- "$1" && pwd)"
here="$(CDPATH= cd -- "$(dirname "$0")" && pwd)"
mkdir -p "$2"
out="$(CDPATH= cd -- "$2" && pwd)"
target="arm64-apple-macos26.0"
for module in CustosCore CustosPlatformMac CustosInventory CustosCleanup CustosSession; do
    swiftc -O -wmo -swift-version 6 -target "$target" -parse-as-library \
        -module-name "$module" -I "$out" \
        -emit-module -emit-module-path "$out/$module.swiftmodule" \
        -emit-library -static -o "$out/lib$module.a" \
        "$sources/$module"/*.swift
done
swiftc -O -swift-version 6 -target "$target" -I "$out" -L "$out" \
    -lCustosSession -lCustosCleanup -lCustosInventory -lCustosPlatformMac -lCustosCore \
    "$here/main.swift" -o "$out/swift-scan"
echo "$out/swift-scan"
