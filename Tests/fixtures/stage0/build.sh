#!/bin/sh
# Reproduce the 30 November 2026 probes. Run from a fresh
# /private/tmp/custos-discovery.* directory after copying these sources there.
set -eu
mkdir -p cache-clang cache-go
clang -O2 -c probe.c -o probe.o
swiftc -O -module-cache-path "$PWD/cache-clang" -import-objc-header probe.h bridge.swift probe.o -o bridge
swiftc -O -module-cache-path "$PWD/cache-clang" walk.swift -o walk-swift
GOTOOLCHAIN=local GOPROXY=off GOCACHE="$PWD/cache-go" go build -o walk-go walk.go
./bridge
