#!/usr/bin/env bash
set -uo pipefail
repo=$(cd "$(dirname "$0")/.." && pwd)
programs=(tests/hello_world cmd/go2rust-rules/testdata/files_processes_http cmd/go2rust-rules/testdata/system_only_files cmd/go2rust-rules/testdata/assembly_that_only_jumps cmd/go2rust-rules/testdata/comments)
usage="usage: rules_cross.sh translate <dir> | run <dir> | same <dir> <dir>"
command=${1:?$usage}
dir=${2:?$usage}
suffix=$(go env GOEXE) || exit 1

translate() {
    mkdir -p "$dir/bin"
    dir=$(cd "$dir" && pwd)
    git -C "$repo" ls-files -z rt | tar -C "$repo" -c --null -T - -f - | tar -x -C "$dir" -f - || exit 1
    (cd "$repo" && go build -o "$dir/bin/go2rust-rules$suffix" ./cmd/go2rust-rules) || exit 1
    for program in "${programs[@]}" tools/testdata/positions; do
        "$dir/bin/go2rust-rules$suffix" -runtime "$dir/rt" -cache "$dir/stdlib" "$repo/$program" "$dir/out/$(basename "$program")" || exit 1
    done
    mkdir -p "$dir/edit" || exit 1
    printf 'module go2rust/tools/testdata/positions\n' > "$dir/edit/go.mod" || exit 1
    { echo; cat "$repo/tools/testdata/positions/main.go"; } > "$dir/edit/main.go" || exit 1
    "$dir/bin/go2rust-rules$suffix" -runtime "$dir/rt" -cache "$dir/stdlib" "$dir/edit" "$dir/edited/positions" || exit 1
    rm -r "${dir:?}/bin"
    if grep -Erl --include=Cargo.toml 'path = "([A-Za-z]:)?/' "$dir/out" "$dir/edited" "$dir/stdlib"; then
        echo "these crates name a path of the machine that translated them"
        exit 1
    fi
}

run() {
    local jobs go_truth crate
    jobs=${RULES_JOBS:-$(getconf _NPROCESSORS_ONLN)} || exit 1
    dir=$(cd "$dir" && pwd)
    go_truth="$dir/target/go-truth$suffix"
    (cd "$repo" && go build -o "$go_truth" ./tools/go-truth) || exit 1
    failed=0
    for program in "${programs[@]}"; do
        name=$(basename "$program")
        crate=$(awk -F'"' '/^name = / { print $2; exit }' "$dir/out/$name/Cargo.toml") || exit 1
        if (cd "$dir/out/$name" && CARGO_INCREMENTAL=0 CARGO_TARGET_DIR="$dir/target" cargo build -q -j "$jobs") &&
            "$go_truth" -program "$dir/target/debug/$crate$suffix" -profile dev "$repo/$program"; then
            echo "$name ok"
        else
            echo "$name failed"
            failed=1
        fi
    done
    (cd "$repo" && CARGO_BUILD_JOBS="$jobs" go run ./tools/positions "$dir/out/positions") || exit 1
    exit "$failed"
}

same() {
    local other=$1 failed=0
    diff -r -x '*.lines' -x .go2rust-sources -x Cargo.lock "$dir/out" "$other/out" || failed=1
    diff -r -x '*.lines' -x .go2rust-sources "$dir/stdlib" "$other/stdlib" || failed=1
    [[ "$failed" == 0 ]] && echo "the same Rust"
    exit "$failed"
}

case $command in
    translate) translate ;;
    run) run ;;
    same) same "${3:?$usage}" ;;
    *) echo "$usage"; exit 2 ;;
esac
