#!/usr/bin/env bash
# Runs fixtures through the rule emitter (cmd/go2rust-rules) and compares
# each program's output with its expected_output.txt.
#
#   tools/rules_fixtures.sh [fixture ...]    default: every fixture in tests/ and tests/XFAIL/
#
# Environment:
#   RULES_WORK   working directory (default: $TMPDIR/go2rust-rules-fixtures)
#   RULES_JOBS   cargo jobs (default: number of processors)
#
set -u
repo=$(cd "$(dirname "$0")/.." && pwd)
work=${RULES_WORK:-${TMPDIR:-/tmp}/go2rust-rules-fixtures}
jobs=${RULES_JOBS:-$(nproc)}
mkdir -p "$work"
bin="$work/go2rust-rules"
(cd "$repo" && go build -o "$bin" ./cmd/go2rust-rules) || exit 1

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

strip_trace() {
    awk '/^goroutine [0-9]+ \[/ { exit } /^\[signal / { next } { print }'
}

declare -A count
for name in "$@"; do
    src="$repo/tests/$name"
    out="$work/out/$name"
    log="$work/logs/$name"
    mkdir -p "$log"
    cfg="$src/.go2rust.toml"
    if [[ -f "$cfg" ]] && grep -Eq '^(controlled_path_lookup|raw_|non_utf8_file_names)' "$cfg"; then
        echo "$name skip"
        count[skip]=$(( ${count[skip]:-0} + 1 ))
        continue
    fi
    want_status=0
    if [[ -f "$cfg" ]]; then
        s=$(sed -n 's/^exit_status *= *"\{0,1\}\([0-9]*\)"\{0,1\}/\1/p' "$cfg")
        [[ -n "$s" ]] && want_status=$s
    fi
    rm -rf "$out"
    if ! "$bin" -runtime "$repo/rt" -cache "$work/stdlib" "$src" "$out" > "$log/translate.txt" 2>&1; then
        echo "$name translate"
        count[translate]=$(( ${count[translate]:-0} + 1 ))
        continue
    fi
    if ! (cd "$out" && CARGO_INCREMENTAL=0 CARGO_TARGET_DIR="$work/target" cargo build -q -j "$jobs" > "$log/build.txt" 2>&1); then
        echo "$name build"
        count[build]=$(( ${count[build]:-0} + 1 ))
        continue
    fi
    crate=$(awk -F'"' '/^name = / { print $2; exit }' "$out/Cargo.toml")
    exe="$work/target/debug/$crate"
    stdin=/dev/null
    [[ -f "$src/stdin.txt" ]] && stdin="$src/stdin.txt"
    got=$(cd "$src" && timeout 30 "$exe" < "$stdin" 2>&1)
    status=$?
    printf '%s\n' "$got" > "$log/got.txt"
    # The program's binaries: only the standard library's crates are
    # worth keeping between fixtures.
    rm -f -- "${work:?}/target/debug/${crate:?}" "${work:?}/target/debug/${crate:?}.d" "${work:?}/target/debug/deps/${crate//-/_}"-*
    have=$(strip_trace <<< "$got")
    want=$(strip_trace < "$src/expected_output.txt")
    if [[ "$status" -eq "$want_status" && "$have" == "$want" ]]; then
        echo "$name ok"
        count[ok]=$(( ${count[ok]:-0} + 1 ))
    else
        echo "$name run (status $status)"
        count[run]=$(( ${count[run]:-0} + 1 ))
    fi
done
echo "ok=${count[ok]:-0} run=${count[run]:-0} build=${count[build]:-0} translate=${count[translate]:-0} skip=${count[skip]:-0}"
emitter_lines=0
for f in "$repo"/rules/*.go "$repo"/facts/*.go; do
    [[ "$f" == *_test.go ]] && continue
    n=$(wc -l < "$f")
    emitter_lines=$((emitter_lines + n))
done
echo "emitter lines: $emitter_lines in rules/ and facts/, tests not counted"
[[ $(( ${count[run]:-0} + ${count[build]:-0} + ${count[translate]:-0} )) -eq 0 ]]
