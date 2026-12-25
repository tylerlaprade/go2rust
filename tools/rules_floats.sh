#!/usr/bin/env bash
# Compares floating-point results with Go's on this machine, printed in
# full: arithmetic, math and math/cmplx, over chosen and random inputs.
#
#   tools/rules_floats.sh
#
# Environment:
#   RULES_WORK      working directory (default: $TMPDIR/go2rust-rules-floats)
#   RULES_PROFILE   cargo profile (default: release)
#   RULES_JOBS      cargo jobs (default: number of processors)
#
# Exits 0 when every line is the same, 1 otherwise.
set -euo pipefail
repo=$(cd "$(dirname "$0")/.." && pwd)
work=${RULES_WORK:-${TMPDIR:-/tmp}/go2rust-rules-floats}
profile=${RULES_PROFILE:-release}
jobs=${RULES_JOBS:-$(getconf _NPROCESSORS_ONLN)}
built=$profile
[[ $profile == dev ]] && built=debug
without_fused_multiply_add=-d=fmahash=n
mkdir -p "$work"
cd "$repo"

if ! go build -gcflags="all=$without_fused_multiply_add" -o "$work/go" ./tools/testdata/floats > "$work/go-build.txt" 2>&1; then
    tail -n 20 "$work/go-build.txt"
    exit 1
fi
"$work/go" > "$work/go.txt"

go build -o "$work/go2rust-rules" ./cmd/go2rust-rules
"$work/go2rust-rules" -runtime "$repo/rt" -cache "$work/cache" ./tools/testdata/floats "$work/floats"
if ! (cd "$work/floats" && CARGO_TARGET_DIR="$work/target" cargo build -q --profile "$profile" -j "$jobs" > "$work/build.txt" 2>&1); then
    grep -E '^error' -A8 -m 6 "$work/build.txt"
    exit 1
fi
"$work/target/$built/floats" > "$work/rust.txt"

if cmp -s "$work/go.txt" "$work/rust.txt"; then
    awk 'END { print "floats: " NR " lines, 0 differ" }' "$work/go.txt"
    exit 0
fi
paste -d '\n' "$work/go.txt" "$work/rust.txt" | awk '
    NR % 2 { go = $0; name = $1; lines++; next }
    go != $0 {
        if (!count[name]++) first[name] = "  Go:   " go "\n  Rust: " $0
        differ++
    }
    END {
        printf "floats: %d lines, %d differ\n", lines, differ
        for (name in count) printf "%s: %d\n%s\n", name, count[name], first[name]
    }'
exit 1
