#!/usr/bin/env bash
set -euo pipefail
test=${1:?Name a fixture or package/TestName}
mkdir -p "${RULES_WORK:?}"
[[ "$test" =~ ^([a-zA-Z0-9_-]+/)*[a-zA-Z0-9_-]+$ ]] || { echo "Not the name of a test: $test" >&2; exit 2; }
if [[ "$test" =~ ^.+/Test[A-Za-z0-9_]+$ ]]; then
    name=${test##*/}
    go test -count=1 -timeout 20m -v -run "^$name\$" "./${test%/*}" | tee "$RULES_WORK/result"
    grep -F -- "--- PASS: $name (" "$RULES_WORK/result"
else
    [[ -f "tests/$test/main.go" && -f "tests/$test/expected_output.txt" ]] || { echo "tests/$test has no main.go or no expected_output.txt" >&2; exit 2; }
    tools/rules_fixtures.sh "$test" | tee "$RULES_WORK/result"
    grep -Fx "$test ok" "$RULES_WORK/result"
fi
