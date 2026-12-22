#!/usr/bin/env bash
set -euo pipefail
repo=$(cd "$(dirname "$0")/.." && pwd)
work=${RULES_WORK:-${TMPDIR:-/tmp}/go2rust-rules-std}
jobs=${RULES_JOBS:-$(getconf _NPROCESSORS_ONLN)}
targets=(aarch64-apple-darwin x86_64-apple-darwin aarch64-unknown-linux-gnu x86_64-unknown-linux-gnu)
not_importable='(^|/)internal(/|$)|^vendor/|^cmd/|^plugin$|^runtime/(cgo|race|msan|asan)$'
missing='^(runtime/coverage|time/tzdata|weak)$'

rm -rf "${work:?}/src" "${work:?}/out"
mkdir -p "$work/src"
cd "$repo"
packages=$(go list std)
imports=$(grep -vE "$not_importable" <<< "$packages" | grep -vE "$missing" | sed 's/.*/import _ "&"/')
printf 'package main\n\n%s\n\nfunc main() {}\n' "$imports" > "$work/src/main.go"
go_version=$(go list -m -f '{{.GoVersion}}')
printf 'module every\n\ngo %s\n' "$go_version" > "$work/src/go.mod"
go build -o "$work/go2rust-rules" ./cmd/go2rust-rules
"$work/go2rust-rules" -runtime "$repo/rt" -cache "$work/stdlib" "$work/src" "$work/out"

cd "$work/out"
failed=0
for target in "${targets[@]}"; do
    if RUSTFLAGS=-Awarnings cargo check -q --keep-going -j "$jobs" --target "$target" --target-dir "$work/target"; then
        echo "$target ok"
    else
        echo "$target failed"
        failed=1
    fi
done
exit "$failed"
