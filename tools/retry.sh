#!/usr/bin/env bash
set -u
if (( $# == 0 )); then
    echo "usage: tools/retry.sh <command that downloads> [argument...]" >&2
    exit 2
fi
waits=(5 15 45)
try=1
for wait in "${waits[@]}"; do
    "$@" && exit 0
    status=$?
    echo "::warning::try $try of $((${#waits[@]} + 1)) failed with exit status $status, trying again in $wait seconds: $*" >&2
    sleep "$wait"
    try=$((try + 1))
done
exec "$@"
