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
        stacks=$(sudo -n spindump "$pid" 2 -onlyTarget -noFile -noBinary)
        sed -n '/^Process:/,/^Binary Images:/p' <<< "$stacks"
        ;;
    Linux)
        sudo -n apt-get install -yq gdb > /dev/null
        sudo -n gdb -p "$pid" -batch -ex "thread apply all backtrace 40"
        ;;
    *) echo "no way to print stacks on this system" ;;
esac
kill -9 "$pid"
exit 124
