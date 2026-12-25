#!/usr/bin/env bash
set -u
work=$RUNNER_TEMP/hard
mkdir -p "$work"
bad=0
note() { echo "WRONG: $*"; bad=1; }
export GO2RUST_REPORT_SKIPPED_DROPS=1 GO2RUST_SKIPPED_DROPS_FILE=$work/frames.txt
(cd tools/skipped_drops && CARGO_TARGET_DIR=$work/report-tool cargo build -q --locked) || exit 1
collect() {
    [[ -s $work/frames.txt ]] || { note "$1 reported nothing"; return; }
    "$work/report-tool/debug/skipped-drops" "$work/frames.txt" > "$work/drops.txt" || note "$1 report tool"
    sed "s|\$|\t$1|" "$work/drops.txt" >> drops.txt
    rm "$work/frames.txt"
}
go build -o "$work/translate" ./cmd/go2rust-rules || exit 1
for name in sd mx; do
    args=()
    [[ $name == mx ]] && args=(1000)
    (cd "hard/$name" && go run . "${args[@]}" > "$work/$name.go.txt" 2> /dev/null)
    "$work/translate" -runtime "$PWD/rt" -cache "$work/cache" "./hard/$name" "$work/$name" || exit 1
    (cd "$work/$name" && CARGO_TARGET_DIR=$work/target cargo build -q 2> "$work/build.txt") || { tail -20 "$work/build.txt"; exit 1; }
    timeout 1800 "$work/target/debug/$name" "${args[@]}" > "$work/got.txt" 2> "$work/err.txt" || note "$name exit $?"
    cmp -s "$work/$name.go.txt" "$work/got.txt" || note "$name differs"
    collect "$name"
done
for seed in 11 22 23; do
    for tool in order lines; do
        RULES_PROFILE=dev RULES_WORK=$work/$tool RULES_JOBS=4 python3 tools/rules_$tool.py --seed $seed || note "$tool $seed"
        collect "$tool-$seed"
    done
done
python3 tools/skipped_drops.py drops.txt || note "destructors"
exit $bad
