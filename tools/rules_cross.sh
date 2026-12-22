#!/usr/bin/env bash
set -u
repo=$(cd "$(dirname "$0")/.." && pwd)
programs=(tests/hello_world cmd/go2rust-rules/testdata/files_processes_http cmd/go2rust-rules/testdata/system_only_files)
usage="usage: rules_cross.sh translate <dir> | run <dir> | same <dir> <dir>"
command=${1:?$usage}
dir=${2:?$usage}

translate() {
    mkdir -p "$dir/bin"
    dir=$(cd "$dir" && pwd)
    (cd "$repo" && git ls-files -z rt | tar -c --null -T - -f -) | tar -x -C "$dir" -f - || exit 1
    (cd "$repo" && go build -o "$dir/bin/go2rust-rules" ./cmd/go2rust-rules) || exit 1
    for program in "${programs[@]}"; do
        "$dir/bin/go2rust-rules" -runtime "$dir/rt" -cache "$dir/stdlib" "$repo/$program" "$dir/out/$(basename "$program")" || exit 1
    done
    rm -r "${dir:?}/bin"
    if grep -rl --include=Cargo.toml 'path = "/' "$dir/out" "$dir/stdlib"; then
        echo "these crates name a path of the machine that translated them"
        exit 1
    fi
}

run() {
    dir=$(cd "$dir" && pwd)
    failed=0
    for program in "${programs[@]}"; do
        name=$(basename "$program")
        got=$(cd "$dir/out/$name" && CARGO_INCREMENTAL=0 CARGO_TARGET_DIR="$dir/target" RUSTFLAGS=-Awarnings cargo run -q -j "${RULES_JOBS:-$(getconf _NPROCESSORS_ONLN)}" 2>&1)
        status=$?
        if [[ $status -eq 0 && "$got" == "$(cat "$repo/$program/expected_output.txt")" ]]; then
            echo "$name ok"
        else
            printf '%s failed (status %s)\n%s\n' "$name" "$status" "$got"
            failed=1
        fi
    done
    exit "$failed"
}

case $command in
    translate) translate ;;
    run) run ;;
    same) diff -r -x '*.lines' -x .go2rust-sources -x Cargo.lock "$dir/out" "${3:?$usage}/out" && diff -r -x '*.lines' -x .go2rust-sources "$dir/stdlib" "$3/stdlib" && echo "the same Rust" ;;
    *) echo "$usage"; exit 2 ;;
esac
