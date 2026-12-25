#!/usr/bin/env bash
set -eu
work=$RUNNER_TEMP/fl
mkdir -p "$work" "$OUT"
go version
(cd hard/fl && go run . > "$OUT/go.txt")
go build -o "$work/translate" ./cmd/go2rust-rules
"$work/translate" -runtime "$PWD/rt" -cache "$work/cache" ./hard/fl "$work/fl"
for profile in release dev; do
    built=$profile
    [[ $profile == dev ]] && built=debug
    (cd "$work/fl" && CARGO_TARGET_DIR=$work/target cargo build -q --profile $profile 2> "$work/build.txt") || { tail -20 "$work/build.txt"; exit 1; }
    "$work/target/$built/fl" > "$OUT/ours-$profile.txt"
done
wc -l "$OUT"/*.txt
