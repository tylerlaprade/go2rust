#!/usr/bin/env bash
set -u
limit=${1:?usage: tools/run_with_limit.sh <seconds> <command> [argument...]}
shift
"$@" &
pid=$!
while kill -0 "$pid" 2>/dev/null && (( SECONDS < limit )); do
    sleep 1
done
if ! kill -0 "$pid" 2>/dev/null; then
    wait "$pid"
    exit
fi
echo "still running after $limit seconds: $*"
case $(uname -s) in
    Darwin)
        report=$(mktemp)
        sudo -n spindump "$pid" 2 -o "$report" > /dev/null
        sed -n '/^Process:/,/^Binary Images:/p' "$report"
        ;;
    Linux) sudo -n gdb -p "$pid" -batch -ex "thread apply all backtrace 40" ;;
    *) echo "no way to print stacks on this system" ;;
esac
kill -9 "$pid"
exit 124
