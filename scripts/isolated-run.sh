#!/bin/sh
set -eu
if [ "$#" -eq 0 ]; then
    echo "usage: isolated-run.sh COMMAND [ARGUMENTS...]" >&2
    exit 2
fi
real_home="$(eval echo "~$(id -un)")"
real_settings="$real_home/Library/Application Support/Custos"
fingerprint() {
    if [ -e "$real_settings" ]; then
        find "$real_settings" -print0 | sort -z | xargs -0 stat -f '%i %m %z %p %N'
        find "$real_settings" -type f -print0 | sort -z | xargs -0 shasum -a 256
    else
        echo "absent"
    fi
}
sandbox="$(mktemp -d "${TMPDIR:-/tmp}/custos-isolated.XXXXXXXX")"
mkdir -p "$sandbox/home" "$sandbox/state"
before="$(fingerprint)"
status=0
trap ':' INT
if [ "${CUSTOS_KEEP_HOME:-0}" = "1" ]; then
    env CUSTOS_STATE_DIR="$sandbox/state" CUSTOS_TEST_ISOLATION=1 "$@" || status=$?
else
    env HOME="$sandbox/home" CFFIXED_USER_HOME="$sandbox/home" CUSTOS_STATE_DIR="$sandbox/state" CUSTOS_TEST_ISOLATION=1 "$@" || status=$?
fi
after="$(fingerprint)"
if [ "$before" != "$after" ]; then
    echo "isolated-run: the real Custos settings folder changed during the run" >&2
    status=3
fi
if [ "${CUSTOS_KEEP_SANDBOX:-0}" = "1" ]; then
    echo "isolated-run: sandbox kept at $sandbox" >&2
else
    rm -rf -- "$sandbox"
fi
exit "$status"
