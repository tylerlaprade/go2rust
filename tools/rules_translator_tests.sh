#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

builds=(
    TestCargoTestDoesWhatGoTestDoes
    TestAReplacedFmtLeavesSharedCratesWhole
    TestAnEditedProgramGetsBackWhatWasLeftOut
    TestTheTestedPackageIsWrittenOnce
    TestTheSmallestRuntimeHasNothingUnused
    TestLiteralsThatLeaveOutTheirType
)
folders=(
    TestAMovedOutputBuildsAlone
    TestFoldersNamedAlike
    TestProjectsCanShareATargetFolder
)
small=(
    TestPlainIntegersDoWhatGoDoes
    TestPlainProgramsDoWhatGoDoes
)
named=("${builds[@]}" "${folders[@]}" "${small[@]}")
parts=${RULES_JOBS:-2}
if [[ ! "$parts" =~ ^[1-9][0-9]*$ ]]; then
    echo "RULES_JOBS is the number of parts to run at once, not $parts" >&2
    exit 2
fi
case $(uname -s) in
    Darwin) measured=(/usr/bin/time -l) ;;
    Linux) measured=(/usr/bin/time -v) ;;
    *) measured=() ;;
esac
if (( ${#measured[@]} )) && [[ ! -x "${measured[0]}" ]]; then
    echo "tools/rules_translator_tests.sh needs ${measured[0]} to measure memory" >&2
    exit 1
fi

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
command_tests="$work/command.test$(go env GOEXE)"
go test -c -o "$command_tests" ./cmd/go2rust
(cd cmd/go2rust && "$command_tests" -test.list .) | tr -d '\r' > "$work/every"
printf '%s\n' "${named[@]}" > "$work/named"
found=$(grep -cxFf "$work/named" "$work/every" || true)
if [[ "$found" != "${#named[@]}" ]]; then
    echo "tools/rules_translator_tests.sh lists ${#named[@]} tests that build whole projects, and ./cmd/go2rust has $found of them" >&2
    exit 1
fi

measure() {
    local name=$1 folder=$2
    shift 2
    local status=0
    cd "$folder"
    if (( ${#measured[@]} )); then
        "${measured[@]}" -o "$work/$name.used" "$@" || status=$?
        grep -i 'maximum resident set size' "$work/$name.used"
    else
        "$@" || status=$?
    fi
    echo "$name took $SECONDS seconds"
    return "$status"
}
names=()
running=()
start() {
    local name=$1
    names+=("$name")
    measure "$@" > "$work/$name.log" 2>&1 &
    running+=($!)
}

case "${1:-}" in
    builds) printf '%s\n' "${builds[@]}" > "$work/chosen" ;;
    folders) printf '%s\n' "${folders[@]}" > "$work/chosen" ;;
    small) printf '%s\n' "${small[@]}" > "$work/chosen" ;;
    rest)
        grep -vxFf "$work/named" "$work/every" > "$work/chosen"
        start packages . go test -timeout 20m ./rules ./facts ./order ./plain ./prints
        ;;
    *)
        echo "usage: tools/rules_translator_tests.sh builds|folders|small|rest" >&2
        exit 2
        ;;
esac
for (( part = 0; part < parts; part++ )); do
    tests=$(awk -v part="$part" -v parts="$parts" 'NR % parts == part' "$work/chosen" | paste -sd '|' -)
    if [[ -n "$tests" ]]; then
        start "part$part" cmd/go2rust "$command_tests" -test.timeout 20m -test.run "^($tests)\$"
    fi
done

status=0
for i in "${!running[@]}"; do
    if wait "${running[i]}"; then
        echo "${names[i]} passed"
    else
        echo "${names[i]} failed"
        status=1
    fi
    cat "$work/${names[i]}.log"
done
exit "$status"
