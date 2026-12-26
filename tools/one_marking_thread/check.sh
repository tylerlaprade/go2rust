#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
built=$(mktemp -d)
trap 'rm -r "$built"' EXIT
cc -O2 -Wall -dynamiclib -install_name @rpath/slow_wake.dylib -o "$built/slow_wake.dylib" slow_wake.c
cc -O2 -Wall $(pkg-config --cflags bdw-gc) -o "$built/collect" collect.c "$built/slow_wake.dylib" $(pkg-config --libs bdw-gc) -Wl,-rpath,"$built"
echo "collector $(pkg-config --modversion bdw-gc)"
outcome=0
GC_MARKERS=1 "$built/collect" 20 || outcome=$?
if (( outcome != 0 )); then
    echo "one marking thread is no longer enough on a Mac"
    exit 1
fi
for _ in 1 2 3 4 5; do
    outcome=0
    GC_MARKERS=4 "$built/collect" 20 || outcome=$?
    case $outcome in
        0) ;;
        3) exit 0 ;;
        *) echo "the check itself failed with $outcome"; exit 1 ;;
    esac
done
echo "several marking threads no longer hang on a Mac: mark_with_one_thread in rt/src/platform/macos.rs may no longer be needed"
exit 1
