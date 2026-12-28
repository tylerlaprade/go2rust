#!/bin/bash
work="$(cd .. && pwd)/slow"
mkdir -p "$work/before"
go build -o "$work/go2rust.exe" ./cmd/go2rust || exit 1
git archive "$BEFORE" rt > "$work/before.tar"
(cd "$work/before" && tar -xf ../before.tar)
go build -o "$work/slow-go.exe" ./trial-slow || exit 1
for v in after before; do
    rt="$PWD/rt"
    [[ $v = before ]] && rt="$work/before/rt"
    "$work/go2rust.exe" -runtime "$rt" -cache "$work/cache-$v" ./trial-slow "$work/out-$v" > "$work/log" 2>&1 || {
        tail -20 "$work/log"
        exit 1
    }
    (cd "$work/out-$v" && CARGO_TARGET_DIR="$work/target-$v" cargo build -q --release) > "$work/log" 2>&1 || {
        tail -30 "$work/log"
        exit 1
    }
    find "$work/target-$v/release" -maxdepth 1 -name '*.exe' -exec cp {} "$work/slow-$v.exe" \;
done
python trial-slow/time.py "$work"
