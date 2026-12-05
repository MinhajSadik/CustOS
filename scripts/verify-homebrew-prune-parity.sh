#!/bin/sh
set -eu
root="$(CDPATH='' cd -- "$(dirname "$0")/.." && pwd)"

usage() {
    cat <<EOF
Usage: $0

Builds a disposable HOMEBREW_CACHE tree under a temp directory, never the
owner's real Homebrew cache, then asks Homebrew 7.x Cleanup.prune? whether
aged download-named files would prune. Compares that producer answer to the
Custos age rule (both mtime and ctime older than 120 days).

Full \`brew cleanup -n\` is not used here: it walks Cellar, taps, and locks
outside this class and is not CI-stable without network/tap side effects.
EOF
}

die() {
    echo "$*" >&2
    exit 2
}

case "${1:-}" in
    -h|--help|help)
        usage
        exit 0
        ;;
esac

command -v brew >/dev/null 2>&1 || die "Missing required command: brew"
command -v cargo >/dev/null 2>&1 || die "Missing required command: cargo"

cache_parent="$(mktemp -d "${TMPDIR:-/tmp}/custos-homebrew-prune.XXXXXX")"
cleanup() {
    rm -rf "$cache_parent"
}
trap cleanup EXIT INT TERM

cache="$cache_parent/Homebrew"
mkdir -p "$cache/downloads" "$cache/Cask"
printf 'old\n' >"$cache/wget--1.21.4"
printf 'recent\n' >"$cache/curl--8.0.0"
printf 'cask\n' >"$cache/Cask/app--1.0.dmg"
printf '0\n' >"$cache/.cleaned"
printf 'db\n' >"$cache/linkage.db"

producer_out="$(
    HOMEBREW_CACHE="$cache" \
    HOMEBREW_NO_AUTO_UPDATE=1 \
    HOMEBREW_NO_ENV_HINTS=1 \
    HOMEBREW_NO_INSTALL_FROM_API=1 \
    HOMEBREW_NO_ANALYTICS=1 \
    brew ruby -e '
require "cleanup"
now = Time.at(1_700_000_000)
old = now - (120 * 24 * 60 * 60) - 10
recent = now - 3_600
class << DateTime
  define_method(:now) { DateTime.strptime("1700000000", "%s") }
end
def stamp(path, mtime, ctime)
  path.define_singleton_method(:mtime) { mtime }
  path.define_singleton_method(:ctime) { ctime }
  path
end
cache = Pathname(ENV.fetch("HOMEBREW_CACHE"))
rows = [
  ["wget--1.21.4", old, old],
  ["curl--8.0.0", recent, recent],
  ["Cask/app--1.0.dmg", old, old],
  [".cleaned", old, old],
  ["linkage.db", old, old],
]
rows.each do |rel, mtime, ctime|
  path = stamp(cache + rel, mtime, ctime)
  puts "#{rel}\t#{Homebrew::Cleanup.prune?(path, 120)}"
end
'
)"

echo "$producer_out" | awk '
BEGIN { failed = 0 }
{
  rel = $1
  prune = $2
  if (rel == "wget--1.21.4" || rel == "Cask/app--1.0.dmg") {
    if (prune != "true") {
      printf "producer prune? mismatch for %s: got %s want true\n", rel, prune > "/dev/stderr"
      failed = 1
    }
  } else if (rel == "curl--8.0.0") {
    if (prune != "false") {
      printf "producer prune? mismatch for %s: got %s want false\n", rel, prune > "/dev/stderr"
      failed = 1
    }
  } else if (rel == ".cleaned" || rel == "linkage.db") {
    if (prune != "true") {
      printf "producer prune? age bit unexpected for %s: got %s (Custos still excludes by name)\n", rel, prune > "/dev/stderr"
      failed = 1
    }
  } else {
    printf "unexpected producer row: %s\n", rel > "/dev/stderr"
    failed = 1
  }
}
END { exit failed }
' || die "Homebrew Cleanup.prune? did not match the age-prune slice expectations"

echo "Note: .cleaned is skipped by brew cleanup before prune?; linkage.db may age-prune in brew but stays outside Custos download-named class."

cd "$root"
cargo nextest run -p custos-core homebrew_cache --no-fail-fast
cargo nextest run -p custos-scan homebrew_cache_age_prune --no-fail-fast

echo "Homebrew prune? parity on disposable HOMEBREW_CACHE: ok"
echo "Owner real cache was not used."
