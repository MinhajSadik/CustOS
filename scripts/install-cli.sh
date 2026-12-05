#!/bin/sh
set -eu
root="$(CDPATH= cd -- "$(dirname "$0")/.." && pwd)"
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
"$cargo_bin" install --path "$root/crates/custos-cli" --locked --force
echo
echo "Installed: $(command -v custos || echo "$HOME/.cargo/bin/custos")"
echo "Try: custos scan"
echo "     custos move"
echo "     custos custody"
echo "     custos restore"
