#!/usr/bin/env bash
# Self-hosting check for the rule emitter: the translator built by Go
# (stage 0) translates its own source; the Rust it writes is built
# (stage 1); stage 1 translates the same source again. The two
# translations must be the same, file for file.
#
#   tools/rules_selfhost.sh
#
# Environment:
#   RULES_WORK   working directory (default: $TMPDIR/go2rust-rules-selfhost)
#   RULES_JOBS   cargo jobs (default: number of processors)
#
# Translates the committed tree (HEAD), not the working tree. Exits 0
# when the translations match, 1 otherwise.
set -u
repo=$(cd "$(dirname "$0")/.." && pwd)
work=${RULES_WORK:-${TMPDIR:-/tmp}/go2rust-rules-selfhost}
jobs=${RULES_JOBS:-$(getconf _NPROCESSORS_ONLN)}
src="$work/src"
rm -rf -- "${work:?}/src" "${work:?}/A" "${work:?}/B"
mkdir -p "$src"
git -C "$repo" archive --output "$work/src.tar" HEAD go.mod go.sum rt rules facts order cmd || exit 1
tar -x -C "$src" -f "$work/src.tar" || exit 1
cd "$src" || exit 1
suffix=$(go env GOEXE) || exit 1
go build -o "$work/go2rust-rules$suffix" ./cmd/go2rust-rules || exit 1

echo "stage 0 translates the translator"
"$work/go2rust-rules$suffix" ${RULES_TARGETS:+-targets "$RULES_TARGETS"} -runtime "$src/rt" -cache "$work/A/cache" ./cmd/go2rust-rules "$work/A/out" || exit 1

echo "stage 1 builds"
if ! (cd "$work/A/out" && CARGO_INCREMENTAL=0 CARGO_TARGET_DIR="$work/target" cargo build -q -j "$jobs" > "$work/build.txt" 2>&1); then
    grep -E '^error' -A8 -m 6 "$work/build.txt"
    echo "stage 1 does not build"
    exit 1
fi

echo "stage 1 translates the translator"
"$repo/tools/run_with_limit.sh" 1800 "$work/target/debug/out$suffix" ${RULES_TARGETS:+-targets "$RULES_TARGETS"} -runtime "$src/rt" -cache "$work/B/cache" ./cmd/go2rust-rules "$work/B/out" || exit 1

if diff -r -x Cargo.lock -I '^go2rust-key ' "$work/A" "$work/B" > "$work/AB.diff"; then
    shopt -s nullglob
    packages=("$work"/A/cache/*/*/Cargo.toml)
    if (( ${#packages[@]} == 0 )); then
        echo "self-hosting produced no dependency crates" >&2
        exit 1
    fi
    echo "stage 0 and stage 1 write the same Rust: ${#packages[@]} dependency crates"
    exit 0
fi
echo "stage 0 and stage 1 differ, see $work/AB.diff"
head -n 1 "$work/AB.diff"
exit 1
