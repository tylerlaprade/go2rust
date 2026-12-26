#!/usr/bin/env bash
# Runs fixtures through the rule emitter (cmd/go2rust-rules) and compares
# each program's output with its expected_output.txt.
#
#   tools/rules_fixtures.sh [fixture ...]    default: every fixture in tests/ and tests/XFAIL/
#
# Environment:
#   RULES_WORK   working directory (default: $TMPDIR/go2rust-rules-fixtures)
#   RULES_JOBS   cargo jobs (default: number of processors)
#   RULES_PROFILE  cargo profile, such as release (default: dev)
#   RULES_TIMEOUT  how long each program may run (default: 30s)
#
set -u
repo=$(cd "$(dirname "$0")/.." && pwd)
work=${RULES_WORK:-${TMPDIR:-/tmp}/go2rust-rules-fixtures}
jobs=${RULES_JOBS:-$(getconf _NPROCESSORS_ONLN)}
mkdir -p "$work"
bin="$work/go2rust-rules"
go_truth="$work/go-truth"
(cd "$repo" && go build -o "$bin" ./cmd/go2rust-rules && go build -o "$go_truth" ./tools/go-truth) || exit 1
system=$(uname) || exit 1
profile=${RULES_PROFILE:-dev}
built=$profile
[[ "$profile" == dev ]] && built=debug

if [[ $# -eq 0 ]]; then
    # The XFAIL fixtures too: they are the old translator's failures, not
    # the rule emitter's.
    every=()
    for d in "$repo"/tests/*/ "$repo"/tests/XFAIL/*/; do
        d=${d%/}
        if [[ -f "$d/main.go" && -f "$d/expected_output.txt" ]]; then
            every+=("${d#"$repo/tests/"}")
        fi
    done
    set -- "${every[@]}"
fi
if [[ -n "${RULES_SHARD:-}" ]]; then
    shard=${RULES_SHARD%/*}
    shards=${RULES_SHARD#*/}
    mine=()
    position=0
    for name in "$@"; do
        if (( position % shards == shard )); then
            mine+=("$name")
        fi
        position=$((position + 1))
    done
    set -- "${mine[@]}"
fi

if [[ -n "${RULES_SKIPPED_DROPS:-}" ]]; then
    (cd "$repo/tools/skipped_drops" && CARGO_TARGET_DIR="$work/skipped-drops" cargo build -q --locked -j "$jobs") || exit 1
    export GO2RUST_REPORT_SKIPPED_DROPS=1
    : > "$work/drops.txt"
fi

ok=0 run=0 build=0 translate=0 skip=0
for name in "$@"; do
    src="$repo/tests/$name"
    out="$work/out/$name"
    log="$work/logs/$name"
    mkdir -p "$log"
    if [[ "$system" == Darwin ]] && grep -q "^${name#XFAIL/}:" "$repo/tools/go-truth/skipped.txt"; then
        echo "$name skip"
        skip=$((skip + 1))
        continue
    fi
    rm -rf "$out"
    if ! "$bin" ${RULES_TARGETS:+-targets "$RULES_TARGETS"} -runtime "$repo/rt" -cache "$work/stdlib" "$src" "$out" > "$log/translate.txt" 2>&1; then
        echo "$name translate"
        tail -n 40 "$log/translate.txt"
        translate=$((translate + 1))
        continue
    fi
    if ! (cd "$out" && CARGO_INCREMENTAL=0 CARGO_TARGET_DIR="$work/target" cargo build -q --profile "$profile" -j "$jobs" > "$log/build.txt" 2>&1); then
        echo "$name build"
        tail -n 40 "$log/build.txt"
        build=$((build + 1))
        continue
    fi
    crate=$(awk -F'"' '/^name = / { print $2; exit }' "$out/Cargo.toml")
    exe="$work/target/$built/$crate"
    export GO2RUST_SKIPPED_DROPS_FILE="$log/frames.txt"
    rm -f "$log/frames.txt"
    if "$go_truth" -program "$exe" -printed "$log/got.txt" -timeout "${RULES_TIMEOUT:-30s}" "$src" > "$log/run.txt" 2>&1; then
        echo "$name ok"
        ok=$((ok + 1))
    else
        echo "$name run"
        cat "$log/run.txt"
        run=$((run + 1))
    fi
    if [[ -s "$log/frames.txt" ]]; then
        "$work/skipped-drops/debug/skipped-drops" "$log/frames.txt" > "$log/drops.txt" || exit 1
        sed "s|\$|	$name|" "$log/drops.txt" >> "$work/drops.txt"
    fi
    # The program's binaries: only the standard library's crates are
    # worth keeping between fixtures.
    (cd "$out" && CARGO_TARGET_DIR="$work/target" cargo clean -q --profile "$profile" -p "${crate:?}") || exit 1
done
echo "ok=$ok run=$run build=$build translate=$translate skip=$skip"
emitter_lines=0
for f in "$repo"/rules/*.go "$repo"/facts/*.go; do
    [[ "$f" == *_test.go ]] && continue
    n=$(wc -l < "$f")
    emitter_lines=$((emitter_lines + n))
done
if [[ -n "${RULES_SKIPPED_DROPS:-}" ]]; then
    echo "skipped destructors:"
    python3 "$repo/tools/skipped_drops.py" "$work/drops.txt" || run=$((run + 1))
fi
echo "emitter lines: $emitter_lines in rules/ and facts/, tests not counted"
(( run + build + translate == 0 ))
