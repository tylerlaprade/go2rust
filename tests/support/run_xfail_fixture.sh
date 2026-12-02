#!/usr/bin/env bash

test_dir="$1"
test_name="$2"
phase_file="$3"
phase_detail_file="$4"
export GO2RUST_TEST_PHASE_FILE="$phase_file"
export GO2RUST_TEST_PHASE_DETAIL_FILE="$phase_detail_file"
note_fixture_phase "allocating temp workspace"
# macOS sets TMPDIR with a trailing slash, and the doubled slash it would leave
# in PATH entries made from this folder differs from the clean paths Go returns.
tmp_parent=${TMPDIR:-/tmp}
test_tmp_root=$(mktemp -d "${tmp_parent%/}/go2rust-test.XXXXXX")
echo "$$" > "$test_tmp_root/go2rust-test.pid"
trap 'rm -rf "$test_tmp_root"' EXIT
export GO2RUST_TEST_TMP="$test_tmp_root"

if ! prepare_fixture_process "$test_dir" "$test_tmp_root"; then
    echo "ERROR: XFAIL test '$test_name' has an invalid fixture config"
    exit 2
fi

# Run Go version. A problem on the Go side is a real error for an XFAIL
# fixture, not an expected failure, so it exits with status 2.
go_output=""
run_go_fixture "$test_dir" "$test_tmp_root" 2

# Use the shared helper for transpilation and comparison
run_transpile_and_compare "$test_dir" "$go_output"
