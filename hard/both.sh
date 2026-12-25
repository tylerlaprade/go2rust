#!/usr/bin/env bash
set -u
work=$RUNNER_TEMP/hard
mkdir -p "$work"
bad=0
note() { echo "WRONG: $*"; bad=1; }
go build -o "$work/translate" ./cmd/go2rust-rules || exit 1
for name in jp sd; do
    (cd "hard/$name" && go run . > "$work/$name.go.txt" 2> /dev/null)
    "$work/translate" -runtime "$PWD/rt" -cache "$work/cache" "./hard/$name" "$work/$name" || exit 1
done
for way in land unwind report; do
    unset GO2RUST_RECOVER_BY_UNWINDING GO2RUST_REPORT_SKIPPED_DROPS
    [[ $way == unwind ]] && export GO2RUST_RECOVER_BY_UNWINDING=1
    if [[ $way == report ]]; then
        [[ $(uname -m) == aarch64 ]] || continue
        (cd tools/skipped_drops && CARGO_TARGET_DIR=$work/report-tool cargo build -q --locked) || exit 1
        export GO2RUST_REPORT_SKIPPED_DROPS=1 GO2RUST_SKIPPED_DROPS_FILE=$work/frames.txt
    fi
    for profile in dev release; do
        built=$profile
        [[ $profile == dev ]] && built=debug
        for name in jp sd; do
            [[ $way == report && $name == jp ]] && continue
            (cd "$work/$name" && CARGO_TARGET_DIR=$work/target-$way cargo build -q --profile $profile 2> "$work/build.txt") || { tail -20 "$work/build.txt"; exit 1; }
            for run in 1 2 3; do
                timeout 600 "$work/target-$way/$built/$name" > "$work/got.txt" 2> "$work/err.txt" || note "$way $profile $name run $run exit $?"
                diff "$work/$name.go.txt" "$work/got.txt" | head -10
                cmp -s "$work/$name.go.txt" "$work/got.txt" || note "$way $profile $name run $run"
                [[ $way == report ]] && break
            done
            tail -1 "$work/err.txt"
            echo "$way $profile $name done"
        done
    done
    for seed in 11 12 13; do
        RULES_PROFILE=release RULES_WORK=$work/order-$way RULES_JOBS=4 python3 tools/rules_order.py --seed $seed || note "$way order $seed"
        RULES_PROFILE=release RULES_WORK=$work/lines-$way RULES_JOBS=4 python3 tools/rules_lines.py --seed $seed || note "$way lines $seed"
    done
done
if [[ -s $work/frames.txt ]]; then
    "$work/report-tool/debug/skipped-drops" "$work/frames.txt" > "$work/drops.txt" || note "the report tool"
    sed "s|\$|\trandom|" "$work/drops.txt" > frames.txt
    wc -l "$work/frames.txt" frames.txt
    python3 tools/skipped_drops.py frames.txt || note "destructors"
fi
exit $bad
