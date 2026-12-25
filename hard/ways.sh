#!/usr/bin/env bash
set -u
work=$RUNNER_TEMP/hard
mkdir -p "$work"
bad=0
go build -o "$work/translate" ./cmd/go2rust-rules || exit 1
for name in jp mx; do
    (cd "hard/$name" && go run . > "$work/$name.go.txt" 2> /dev/null)
    "$work/translate" -runtime "$PWD/rt" -cache "$work/cache" "./hard/$name" "$work/$name" || exit 1
done
for way in land unwind; do
    [[ $way == unwind ]] && export GO2RUST_RECOVER_BY_UNWINDING=1
    for profile in release dev; do
        built=$profile
        [[ $profile == dev ]] && built=debug
        for name in jp mx; do
            [[ $way/$profile/$name == unwind/dev/mx ]] && continue
            (cd "$work/$name" && CARGO_TARGET_DIR=$work/target-$way cargo build -q --profile $profile 2> "$work/build.txt") || { tail -20 "$work/build.txt"; exit 1; }
            SECONDS=0
            timeout 1500 "$work/target-$way/$built/$name" > "$work/got.txt" 2> "$work/err.txt"
            code=$?
            if [[ $code == 0 ]] && cmp "$work/$name.go.txt" "$work/got.txt"; then
                echo "same $way $profile $name $SECONDS s $(tail -1 "$work/err.txt")"
            else
                echo "WRONG $way $profile $name exit $code"
                diff "$work/$name.go.txt" "$work/got.txt" | head -6 | cut -c1-300
                tail -5 "$work/err.txt"
                bad=1
            fi
        done
    done
done
exit $bad
