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
pattern="^($(IFS='|'; echo "${builds[*]}"))\$"
found=$(go test -list "$pattern" ./cmd/go2rust | grep -c '^Test' || true)
if [[ "$found" != "${#builds[@]}" ]]; then
    echo "tools/rules_translator_tests.sh lists ${#builds[@]} tests that build whole projects, and ./cmd/go2rust has $found of them" >&2
    exit 1
fi

case "${1:-}" in
    builds) go test -timeout 20m -run "$pattern" ./cmd/go2rust ;;
    rest) go test -timeout 20m -skip "$pattern" ./cmd/go2rust ./rules ./facts ./order ./plain ./prints ;;
    *)
        echo "usage: tools/rules_translator_tests.sh builds|rest" >&2
        exit 2
        ;;
esac
