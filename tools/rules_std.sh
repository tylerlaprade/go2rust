#!/usr/bin/env bash
set -euo pipefail
repo=$(cd "$(dirname "$0")/.." && pwd)
work=${RULES_WORK:-${TMPDIR:-/tmp}/go2rust-rules-std}
jobs=${RULES_JOBS:-$(getconf _NPROCESSORS_ONLN)}
targets=(aarch64-apple-darwin x86_64-apple-darwin aarch64-unknown-linux-gnu x86_64-unknown-linux-gnu x86_64-pc-windows-msvc aarch64-pc-windows-msvc)
not_importable='(^|/)internal(/|$)|^vendor/|^cmd/|^plugin$|^runtime/(cgo|race|msan|asan)$'

cd "$repo"
if GOEXPERIMENT=nosimdstable go env GOEXPERIMENT > /dev/null 2>&1; then
    export GOEXPERIMENT=nosimdstable
fi
packages=$(go list std)
importable=$(grep -vE "$not_importable" <<< "$packages")
go_version=$(go list -m -f '{{.GoVersion}}')
suffix=$(go env GOEXE)
go build -o "$work/go2rust-rules$suffix" ./cmd/go2rust-rules

rm -rf "${work:?}/src" "${work:?}/out"
mkdir -p "$work/src"
{
    printf 'package main\n\n'
    while read -r package; do
        printf 'import _ "%s"\n' "$package"
    done <<< "$importable"
    printf '\nfunc main() {}\n'
} > "$work/src/main.go"
printf 'module every\n\ngo %s\n' "$go_version" > "$work/src/go.mod"
"$work/go2rust-rules$suffix" -runtime "$repo/rt" -cache "$work/stdlib" "$work/src" "$work/out"

cd "$work/out"
failed=0
for target in "${targets[@]}"; do
    if cargo check -q --keep-going -j "$jobs" --target "$target" --target-dir "$work/target"; then
        echo "$target ok"
    else
        echo "$target failed"
        failed=1
    fi
done
exit "$failed"
