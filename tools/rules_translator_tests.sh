#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

builds=(
    TestAMovedOutputBuildsAlone
    TestAnEditedProgramGetsBackWhatWasLeftOut
    TestCargoTestDoesWhatGoTestDoes
    TestTheSmallestRuntimeHasNothingUnused
    TestFoldersNamedAlike
    TestPlainIntegersDoWhatGoDoes
    TestPlainProgramsDoWhatGoDoes
    TestProjectsCanShareATargetFolder
)
parts=4

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
command_tests="$work/command.test$(go env GOEXE)"
go test -c -o "$command_tests" ./cmd/go2rust
(cd cmd/go2rust && "$command_tests" -test.list .) | tr -d '\r' > "$work/every"
printf '%s\n' "${builds[@]}" > "$work/builds"
found=$(grep -cxFf "$work/builds" "$work/every" || true)
if [[ "$found" != "${#builds[@]}" ]]; then
    echo "tools/rules_translator_tests.sh lists ${#builds[@]} tests that build whole projects, and ./cmd/go2rust has $found of them" >&2
    exit 1
fi

names=()
running=()
start() {
    local name=$1
    shift
    names+=("$name")
    "$@" > "$work/$name.log" 2>&1 &
    running+=($!)
}
run_part() {
    cd cmd/go2rust
    "$command_tests" -test.timeout 20m -test.run "^($1)\$"
}

case "${1:-}" in
    builds) grep -xFf "$work/builds" "$work/every" > "$work/chosen" ;;
    rest)
        grep -vxFf "$work/builds" "$work/every" > "$work/chosen"
        start packages go test -timeout 20m ./rules ./facts ./order ./plain
        ;;
    *)
        echo "usage: tools/rules_translator_tests.sh builds|rest" >&2
        exit 2
        ;;
esac
for (( part = 0; part < parts; part++ )); do
    tests=$(awk -v part="$part" -v parts="$parts" 'NR % parts == part' "$work/chosen" | paste -sd '|' -)
    if [[ -n "$tests" ]]; then
        start "part$part" run_part "$tests"
    fi
done

status=0
for i in "${!running[@]}"; do
    if wait "${running[i]}"; then
        result=passed
    else
        result=failed
        status=1
    fi
    echo "${names[i]} $result, $SECONDS seconds after the start"
    cat "$work/${names[i]}.log"
done
exit "$status"
