#!/usr/bin/env bash
set -euo pipefail
repo=$(cd "$(dirname "$0")/.." && pwd)
work=${RULES_WORK:-${TMPDIR:-/tmp}/go2rust-rules-std}
jobs=${RULES_JOBS:-$(getconf _NPROCESSORS_ONLN)}
targets=(aarch64-apple-darwin x86_64-apple-darwin aarch64-unknown-linux-gnu x86_64-unknown-linux-gnu)
not_importable='(^|/)internal(/|$)|^vendor/|^cmd/|^plugin$|^runtime/(cgo|race|msan|asan)$'
missing=(runtime/coverage time/tzdata weak)

cd "$repo"
packages=$(go list std)
importable=$(grep -vE "$not_importable" <<< "$packages")
go_version=$(go list -m -f '{{.GoVersion}}')
go build -o "$work/go2rust-rules" ./cmd/go2rust-rules

importing() {
    local program=$1
    shift
    rm -rf "${work:?}/src/$program" "${work:?}/out/$program"
    mkdir -p "$work/src/$program"
    {
        printf 'package main\n\n'
        printf 'import _ "%s"\n' "$@"
        printf '\nfunc main() {}\n'
    } > "$work/src/$program/main.go"
    printf 'module %s\n\ngo %s\n' "$program" "$go_version" > "$work/src/$program/go.mod"
    "$work/go2rust-rules" -runtime "$repo/rt" -cache "$work/stdlib" "$work/src/$program" "$work/out/$program"
}

importable=$(grep -vxF "$(printf '%s\n' "${missing[@]}")" <<< "$importable")
read -r -d '' -a present <<< "$importable" || true
importing present "${present[@]}"
importing missing "${missing[@]}"

export RUSTFLAGS=-Awarnings
export CARGO_TARGET_DIR="$work/target"
failed=0
for target in "${targets[@]}"; do
    if (cd "$work/out/present" && cargo check -q --keep-going -j "$jobs" --target "$target"); then
        echo "$target ok"
    else
        echo "$target failed"
        failed=1
    fi
    (cd "$work/out/missing" && cargo check -q --keep-going -j "$jobs" --target "$target") > "$work/missing.txt" 2>&1 || true
    for package in "${missing[@]}"; do
        if ! grep -qF "could not compile \`go_${package//\//_}\`" "$work/missing.txt"; then
            echo "$target compiles $package now: take it off the missing list"
            failed=1
        fi
    done
done
exit "$failed"
