#!/usr/bin/env bats

setup_file() {
    # find tests -name "*.rs" -type f -delete 2>/dev/null || true
    # find tests -name "Cargo.toml" -type f -delete 2>/dev/null || true
    # find tests -name "Cargo.lock" -type f -delete 2>/dev/null || true

    if [[ -n "${GO2RUST_TEST_BINARY:-}" ]]; then
        if [[ ! -x "$GO2RUST_TEST_BINARY" ]]; then
            echo "GO2RUST_TEST_BINARY is not executable: $GO2RUST_TEST_BINARY"
            return 1
        fi
    elif [[ "${GO2RUST_TEST_BINARY_READY:-}" != "1" ]]; then
        go build -o go2rust ./go
    fi
}

# Helper to run a command and prefix stdout/stderr
run_with_prefix() {
    local tmp_root="${GO2RUST_TEST_TMP:-${TMPDIR:-/tmp}}"
    mkdir -p "$tmp_root"
    local stdout_file
    stdout_file=$(mktemp "$tmp_root/go2rust-stdout.XXXXXX")
    local stderr_file
    stderr_file=$(mktemp "$tmp_root/go2rust-stderr.XXXXXX")
    
    # Run command, capturing stdout and stderr separately
    "$@" >"$stdout_file" 2>"$stderr_file"
    local exit_code=$?
    
    # Interleave the outputs with prefixes, preserving order as much as possible
    while IFS= read -r line; do
        echo "[stdout] $line"
    done < "$stdout_file"
    
    while IFS= read -r line; do
        echo "[stderr] $line"
    done < "$stderr_file"
    
    rm -f "$stdout_file" "$stderr_file"
    
    # Return the original exit code
    return "$exit_code"
}

cargo_run_quiet() {
    local -a cargo_offline_args
    read -r -a cargo_offline_args <<< "${GO2RUST_CARGO_OFFLINE_ARGS:-}"
    run_with_prefix cargo "${cargo_offline_args[@]}" run --quiet
}

compile_and_run_rust() {
    local rust_file="$1"
    local input_file="$2"
    local temp_dir
    local tmp_root="${GO2RUST_TEST_TMP:-${TMPDIR:-/tmp}}"
    mkdir -p "$tmp_root"
    temp_dir=$(mktemp -d "$tmp_root/go2rust-rust-work.XXXXXX")
    local exit_code=0

    mkdir -p "$temp_dir/src"
    cp "$rust_file" "$temp_dir/src/main.rs"

    cat > "$temp_dir/Cargo.toml" << CARGO_EOF
[package]
name = "test_program"
version = "0.1.0"
edition = "2021"
CARGO_EOF

    if [[ -n "$input_file" ]]; then
        if (cd "$temp_dir" && cargo_run_quiet < "$input_file"); then
            exit_code=0
        else
            exit_code=$?
        fi
    else
        if (cd "$temp_dir" && cargo_run_quiet); then
            exit_code=0
        else
            exit_code=$?
        fi
    fi

    rm -rf "$temp_dir"
    return "$exit_code"
}

# Simple comparison function
compare_outputs() {
    local go_output="$1"
    local rust_output="$2"
    
    # Simple string comparison
    if [[ "$go_output" = "$rust_output" ]]; then
        return 0
    else
        return 1
    fi
}

indent_lines() {
    local text="$1"
    echo "  ${text//$'\n'/$'\n  '}"
}

fixture_config_value() {
    local test_dir="$1"
    local key="$2"
    local config_file="$test_dir/.go2rust.toml"
    [[ -f "$config_file" ]] || return 0
    awk -v key="$key" '
        $0 ~ "^[[:space:]]*" key "[[:space:]]*=" {
            sub(/^[^=]*=[[:space:]]*/, "")
            if (match($0, /^"[^"]*"|^\047[^\047]*\047/)) {
                print substr($0, 2, RLENGTH - 2)
            } else {
                sub(/[[:space:]#].*$/, "")
                print
            }
            exit
        }
    ' "$config_file"
}

fixture_timeout() {
    local test_dir="$1"
    local configured_timeout
    configured_timeout=$(fixture_config_value "$test_dir" "test_timeout")
    if [[ -n "$configured_timeout" ]]; then
        echo "$configured_timeout"
    else
        echo "${TEST_TIMEOUT:-60s}"
    fi
}

note_fixture_phase() {
    local phase="$1"
    [[ -n "${GO2RUST_TEST_PHASE_FILE:-}" ]] || return 0
    printf "%s\n" "$phase" > "$GO2RUST_TEST_PHASE_FILE"
}

report_fixture_timeout() {
    local timeout="$1"
    local phase_file="$2"
    local detail_file="$3"
    local phase=""
    if [[ -r "$phase_file" ]]; then
        phase=$(cat "$phase_file" 2>/dev/null || true)
    fi
    if [[ -n "$phase" ]]; then
        echo "Test timed out after $timeout (last phase: $phase)"
    else
        echo "Test timed out after $timeout"
    fi
    if [[ -s "$detail_file" ]]; then
        local tail_lines="${GO2RUST_TEST_TIMEOUT_TAIL_LINES:-20}"
        echo "Last phase output:"
        local detail_tail
        detail_tail=$(tail -n "$tail_lines" "$detail_file")
        indent_lines "$detail_tail"
    fi
}

# Helper function that handles transpilation, Rust compilation, and output comparison
# Takes test_dir and go_output as parameters
# fixture_stdin is the input a fixture's program reads: its stdin.txt, or
# nothing. The path is absolute, since the programs run in the fixture's
# directory.
fixture_stdin() {
    if [[ -f "$1/stdin.txt" ]]; then
        local dir
        dir=$(cd "$1" && pwd)
        echo "$dir/stdin.txt"
    else
        echo /dev/null
    fi
}

# strip_go_panic_trace drops what a program prints after a panic's message
# that differs from run to run: Go's goroutine trace, from its first
# "goroutine N [...]" line on, and the [signal ...] line of a fault.
strip_go_panic_trace() {
    printf '%s\n' "$1" | awk '/^goroutine [0-9]+ \[/ { exit } /^\[signal / { next } { print }'
}

# The process a fixture's Go program and its translation both run in, and the
# Go side of the comparison. run_fixture.sh and run_xfail_fixture.sh share
# these, so passing and XFAIL fixtures run the same way.
#
# .go2rust.toml can ask for:
#   stdin.txt (a file, not a key)    the programs' standard input
#   exit_status = "N"                the status both programs must end with
#   controlled_path_lookup = "true"  two PATH directories for LookPath order
#   raw_env_hex = "NAME=HEX"         one environment variable holding raw bytes
#   raw_argv_hex = "HEX"             one command-line argument holding raw bytes
#   raw_cwd_hex = "HEX"              a private working directory "cwd-<bytes>"
#   raw_cwd_entry_hex = "HEX"        an empty file of that name inside it
#   raw_cwd_symlink_hex = "HEX=HEX"  a relative symlink inside it, link=target
#   non_utf8_file_names = "true"     the programs make file names that are not
#                                    valid UTF-8
# The raw_* keys let OS-boundary fixtures hand both programs the same bytes
# that are not valid UTF-8.

# A runner exits with this status when the fixture cannot run on this machine
# at all; its last phase says why.
export GO2RUST_TEST_SKIP_STATUS=3

# skip_fixture PHASE_FILE DETAIL_FILE reports the test as skipped, giving the
# runner's last phase as the reason.
skip_fixture() {
    local reason
    reason=$(cat "$1")
    rm -f "$1" "$2"
    skip "$reason"
}

# decode_fixture_hex VAR HEX [path-segment] stores the bytes HEX spells in VAR.
# It fails on anything but whole hex bytes and on NUL, which no argument,
# environment entry or path can hold; for a path segment, also on "/".
decode_fixture_hex() {
    local hex=$2
    local segment=${3:-}
    if [[ -z "$hex" || "$hex" =~ [^0-9A-Fa-f] ]] || (( ${#hex} % 2 != 0 )); then
        return 1
    fi
    local decoded="" pair byte
    while [[ -n "$hex" ]]; do
        pair=${hex:0:2}
        hex=${hex:2}
        if [[ "${pair,,}" == "00" ]] || [[ "$segment" == "path-segment" && "${pair,,}" == "2f" ]]; then
            return 1
        fi
        printf -v byte '%b' "\\x$pair"
        decoded+=$byte
    done
    printf -v "$1" '%s' "$decoded"
}

# prepare_fixture_process TEST_DIR TMP_ROOT sets up what the fixture's config
# asks of the process and exports it for run_fixture_process.
prepare_fixture_process() {
    local test_dir=$1
    local tmp_root=$2
    local spec name target value

    # Some filesystems refuse names that are not valid UTF-8 (macOS's APFS
    # does), and there such a fixture's programs cannot run.
    local non_utf8_file_names
    non_utf8_file_names=$(fixture_config_value "$test_dir" "non_utf8_file_names")
    if [[ "$non_utf8_file_names" = "true" ]]; then
        local probe_error
        if ! probe_error=$(mkdir -- "$tmp_root/probe-"$'\xfa' 2>&1); then
            note_fixture_phase "this filesystem refuses file names that are not valid UTF-8 (${probe_error##*: })"
            exit "$GO2RUST_TEST_SKIP_STATUS"
        fi
        rmdir -- "$tmp_root/probe-"$'\xfa'
    fi

    # LookPath order fixtures need the Go and Rust programs to observe the
    # same controlled PATH prefix. The first command is executable in both
    # directories; the fallback command is non-executable in the first and
    # executable in the second.
    local controlled_path_lookup
    controlled_path_lookup=$(fixture_config_value "$test_dir" "controlled_path_lookup")
    if [[ "$controlled_path_lookup" = "true" ]]; then
        local first_path_dir="$tmp_root/path-first"
        local second_path_dir="$tmp_root/path-second"
        mkdir -p "$first_path_dir" "$second_path_dir"
        local command_path
        for command_path in \
            "$first_path_dir/go2rust-path-first" \
            "$second_path_dir/go2rust-path-first" \
            "$first_path_dir/go2rust-path-fallback" \
            "$second_path_dir/go2rust-path-fallback"; do
            printf '#!/bin/sh\nexit 0\n' > "$command_path"
        done
        chmod 0755 \
            "$first_path_dir/go2rust-path-first" \
            "$second_path_dir/go2rust-path-first" \
            "$second_path_dir/go2rust-path-fallback"
        chmod 0644 "$first_path_dir/go2rust-path-fallback"
        export GO2RUST_TEST_PATH_FIRST="$first_path_dir"
        export GO2RUST_TEST_PATH_SECOND="$second_path_dir"
        export GO2RUST_TEST_RUNTIME_PATH="$first_path_dir:$second_path_dir:$PATH"
    fi

    spec=$(fixture_config_value "$test_dir" "raw_env_hex")
    if [[ -n "$spec" ]]; then
        name=${spec%%=*}
        if [[ "$spec" != *=* || ! "$name" =~ ^[A-Za-z_][A-Za-z0-9_]*$ ]] ||
           ! decode_fixture_hex value "${spec#*=}"; then
            echo "Invalid raw_env_hex fixture config: $spec"
            return 1
        fi
        export GO2RUST_TEST_RAW_ENV_NAME="$name"
        export GO2RUST_TEST_RAW_ENV_VALUE="$value"
    fi

    spec=$(fixture_config_value "$test_dir" "raw_argv_hex")
    if [[ -n "$spec" ]]; then
        if ! decode_fixture_hex value "$spec"; then
            echo "Invalid raw_argv_hex fixture config: $spec"
            return 1
        fi
        export GO2RUST_TEST_RAW_ARG="$value"
    fi

    spec=$(fixture_config_value "$test_dir" "raw_cwd_hex")
    if [[ -n "$spec" ]]; then
        if ! decode_fixture_hex value "$spec" path-segment; then
            echo "Invalid raw_cwd_hex fixture config: $spec"
            return 1
        fi
        export GO2RUST_TEST_RAW_CWD="$tmp_root/cwd-$value"
        mkdir -- "$GO2RUST_TEST_RAW_CWD"
    fi

    # The entry and the symlink stay in place for both runs, so both programs
    # observe the same filesystem.
    spec=$(fixture_config_value "$test_dir" "raw_cwd_entry_hex")
    if [[ -n "$spec" ]]; then
        if [[ -z "${GO2RUST_TEST_RAW_CWD:-}" ]] || ! decode_fixture_hex value "$spec" path-segment; then
            echo "Invalid raw_cwd_entry_hex fixture config (it needs raw_cwd_hex): $spec"
            return 1
        fi
        touch -- "$GO2RUST_TEST_RAW_CWD/$value"
    fi

    spec=$(fixture_config_value "$test_dir" "raw_cwd_symlink_hex")
    if [[ -n "$spec" ]]; then
        if [[ -z "${GO2RUST_TEST_RAW_CWD:-}" || "$spec" != *=* ]] ||
           ! decode_fixture_hex name "${spec%%=*}" path-segment ||
           ! decode_fixture_hex target "${spec#*=}" path-segment; then
            echo "Invalid raw_cwd_symlink_hex fixture config (it needs raw_cwd_hex): $spec"
            return 1
        fi
        ln -s -- "$target" "$GO2RUST_TEST_RAW_CWD/$name"
    fi
}

# run_fixture_process DIR COMMAND... runs COMMAND from the raw working
# directory if the fixture has one (otherwise DIR), with the controlled PATH
# and the raw environment variable. The caller adds the raw argument, since
# for cargo it goes after "--".
run_fixture_process() {
    local dir=${GO2RUST_TEST_RAW_CWD:-$1}
    local limit
    limit=$(fixture_timeout "$1")
    shift
    local -a environment=("PATH=${GO2RUST_TEST_RUNTIME_PATH:-$PATH}")
    if [[ -n "${GO2RUST_TEST_RAW_ENV_NAME:-}" ]]; then
        environment+=("$GO2RUST_TEST_RAW_ENV_NAME=$GO2RUST_TEST_RAW_ENV_VALUE")
    fi
    local command_file
    command_file=$(mktemp "${GO2RUST_TEST_TMP:-${TMPDIR:-/tmp}}/go2rust-command.XXXXXX")
    printf '%s\0' env "${environment[@]}" "$@" > "$command_file"
    local status=0
    (cd "$dir" && timeout -k "${TEST_TIMEOUT_KILL_AFTER:-5s}" "$limit" bash -c 'mapfile -d "" -t command < "$1" && exec "${command[@]}"' bash "$command_file") || status=$?
    rm -f "$command_file"
    if [[ "$status" -eq 124 ]]; then
        echo "The program was still running after $limit"
    fi
    return "$status"
}

# run_go_fixture TEST_DIR TMP_ROOT FAILURE_STATUS runs the fixture's Go program
# and leaves what it printed in go_output, checked against
# expected_output.txt (which it writes when missing). When Go cannot build or
# run the fixture, or prints something else, it reports why and exits the
# runner with FAILURE_STATUS.
run_go_fixture() {
    local test_dir=$1
    local tmp_root=$2
    local failure_status=$3

    if [[ -f "$test_dir/go.mod" ]]; then
        note_fixture_phase "go mod download"
        local mod_download_output
        if ! mod_download_output=$(cd "$test_dir" && go mod download 2>&1); then
            echo "Go module download failed:"
            echo "$mod_download_output"
            exit "$failure_status"
        fi
    fi

    # The program is built and then run, rather than run with go run: go run
    # reports every failure as status 1, and a raw working directory is not
    # the package's directory.
    note_fixture_phase "go build"
    local go_binary="$tmp_root/go-fixture"
    local go_build_output
    if ! go_build_output=$(cd "$test_dir" && go build -o "$go_binary" . 2>&1); then
        echo "Go compilation failed:"
        echo "$go_build_output"
        exit "$failure_status"
    fi

    # A fixture whose program ends with a status other than 0, such as a
    # panic that nothing recovers (status 2), names it as exit_status. Both
    # programs must end with that status, and their output is compared up to
    # Go's goroutine trace, which the translation cannot reproduce.
    local expected_exit_status
    expected_exit_status=$(fixture_config_value "$test_dir" "exit_status")
    export GO2RUST_TEST_EXIT_STATUS="${expected_exit_status:-0}"

    local -a go_command=("$go_binary")
    if [[ -n "${GO2RUST_TEST_RAW_ARG+x}" ]]; then
        go_command+=("$GO2RUST_TEST_RAW_ARG")
    fi
    local stdin_file
    stdin_file=$(fixture_stdin "$test_dir")
    note_fixture_phase "go run"
    local go_exit_status=0
    go_output=$(run_fixture_process "$test_dir" "${go_command[@]}" 2>&1 < "$stdin_file") || go_exit_status=$?
    if [[ "$go_exit_status" -ne "$GO2RUST_TEST_EXIT_STATUS" ]]; then
        if [[ -n "$expected_exit_status" ]]; then
            echo "Go program exited with status $go_exit_status, not $expected_exit_status:"
        else
            echo "Go execution failed:"
        fi
        echo "$go_output"
        exit "$failure_status"
    fi
    if [[ -n "$expected_exit_status" ]]; then
        go_output=$(strip_go_panic_trace "$go_output")
    fi

    local expected_file="$test_dir/expected_output.txt"
    if [[ -f "$expected_file" ]]; then
        local expected_output
        expected_output=$(cat "$expected_file")
        if [[ "$go_output" != "$expected_output" ]]; then
            echo ""
            echo "ERROR: Go output doesn't match expected (non-deterministic?):"
            echo ""
            echo "Expected output:"
            echo "$expected_output"
            echo ""
            echo "Actual Go output:"
            echo "$go_output"
            echo ""
            echo "This likely means the Go test produces non-deterministic output."
            echo "Please update the test to ensure deterministic output (e.g., sort map keys before iteration)."
            exit "$failure_status"
        fi
    else
        # Save the Go output as expected for future runs
        echo "$go_output" > "$expected_file"
    fi
}

# The platform the committed Rust under tests/ is translated for: CI's.
export GO2RUST_SNAPSHOT_GOOS=linux
export GO2RUST_SNAPSHOT_GOARCH=amd64

run_transpile_and_compare() {
    local test_dir="$1"
    local go_output="$2"
    
    # Check for test-specific configuration
    local external_mode
    external_mode=$(fixture_config_value "$test_dir" "external_packages")
    local source_stdlib_packages
    source_stdlib_packages=$(fixture_config_value "$test_dir" "source_stdlib_packages")

    # Build transpile command with appropriate flags
    local transpiler="${GO2RUST_TEST_BINARY:-./go2rust}"
    local -a transpile_args=()
    if [[ -n "$external_mode" ]]; then
        transpile_args+=("--external-packages=$external_mode")
    fi
    if [[ -n "$source_stdlib_packages" ]]; then
        transpile_args+=("--source-stdlib-packages=$source_stdlib_packages")
    fi
    # The committed Rust is the translation for CI's platform, since Go's
    # stdlib, and so the translation, differs from platform to platform.
    # Elsewhere the fixture is also translated for this machine, into temp
    # space, and that translation is the one built and run.
    local host_os host_arch
    host_os=$(go env GOHOSTOS)
    host_arch=$(go env GOHOSTARCH)
    local -a snapshot_env=()
    local rust_dir="$test_dir"
    if [[ "$host_os/$host_arch" != "$GO2RUST_SNAPSHOT_GOOS/$GO2RUST_SNAPSHOT_GOARCH" ]]; then
        snapshot_env=(GOOS="$GO2RUST_SNAPSHOT_GOOS" GOARCH="$GO2RUST_SNAPSHOT_GOARCH")
        rust_dir=$(mktemp -d "${GO2RUST_TEST_TMP:-${TMPDIR:-/tmp}}/go2rust-host-rust.XXXXXX")
    fi
    local transpile_output
    note_fixture_phase "transpiling"
    if ! transpile_output=$(env "${snapshot_env[@]}" "$transpiler" "${transpile_args[@]}" "$test_dir" 2>&1); then
        echo "Transpilation failed:"
        indent_lines "$transpile_output"
        return 1
    fi

    # If expected_main.rs is present, the freshly-transpiled main.rs must
    # match it byte-for-byte. This pins the generated Rust shape for
    # fixtures that document a specific lowering decision (e.g., bare
    # scalar return types). Without that file, generated Rust is allowed
    # to drift freely between runs.
    if [[ -f "$test_dir/expected_main.rs" ]]; then
        local diff_root="${GO2RUST_TEST_TMP:-${TMPDIR:-/tmp}}"
        mkdir -p "$diff_root"
        local diff_file
        diff_file=$(mktemp "$diff_root/go2rust-rust-diff.XXXXXX")
        if ! diff -u "$test_dir/expected_main.rs" "$test_dir/main.rs" > "$diff_file" 2>&1; then
            echo ""
            echo "Generated Rust does not match expected_main.rs:"
            sed "s/^/  /" "$diff_file"
            rm -f "$diff_file"
            return 1
        fi
        rm -f "$diff_file"
    fi

    if [[ "${GO2RUST_TEST_TRANSPILE_ONLY:-0}" = "1" ]]; then
        return 0
    fi

    if [[ "$rust_dir" != "$test_dir" ]]; then
        note_fixture_phase "transpiling for $host_os/$host_arch"
        if ! transpile_output=$("$transpiler" "${transpile_args[@]}" --output-dir "$rust_dir" "$test_dir" 2>&1); then
            echo "Transpilation for $host_os/$host_arch failed:"
            indent_lines "$transpile_output"
            return 1
        fi
    fi

    # Run Rust version with faster compilation settings
    # -A warnings: Allow all warnings (don't spend time on lints)
    # -C opt-level=0: No optimizations (fastest compilation)
    # -C debuginfo=0: No debug symbols (smaller binary, faster linking)
    local cargo_target_dir
    local remove_cargo_target=false
    if [[ -n "${GO2RUST_TEST_CARGO_TARGET_DIR:-}" ]]; then
        cargo_target_dir="$GO2RUST_TEST_CARGO_TARGET_DIR"
        mkdir -p "$cargo_target_dir"
    elif [[ -n "${GO2RUST_TEST_TMP:-}" ]]; then
        cargo_target_dir="$GO2RUST_TEST_TMP/cargo-target"
        mkdir -p "$cargo_target_dir"
    else
        cargo_target_dir=$(mktemp -d "${TMPDIR:-/tmp}/go2rust-cargo-target.XXXXXX")
        echo "$$" > "$cargo_target_dir/go2rust-test.pid"
        remove_cargo_target=true
    fi

    local -a cargo_offline_args
    read -r -a cargo_offline_args <<< "${GO2RUST_CARGO_OFFLINE_ARGS:-}"

    local cargo_output_file="${GO2RUST_TEST_PHASE_DETAIL_FILE:-}"
    local remove_cargo_output_file=false
    if [[ -z "$cargo_output_file" ]]; then
        cargo_output_file=$(mktemp "${TMPDIR:-/tmp}/go2rust-cargo-output.XXXXXX")
        remove_cargo_output_file=true
    fi

    local cargo_build_exit_code
    note_fixture_phase "cargo build"
    : > "$cargo_output_file"
    if (cd "$rust_dir" && CARGO_TARGET_DIR="$cargo_target_dir" RUSTFLAGS="-A warnings -C opt-level=0 -C debuginfo=0" cargo "${cargo_offline_args[@]}" build >"$cargo_output_file" 2>&1); then
        cargo_build_exit_code=0
    else
        cargo_build_exit_code=$?
    fi
    # Offline mode only says a registry index exists, not that it holds every
    # crate the generated code needs. When Cargo names --offline as the reason
    # it failed, the build fetches them once; later builds find them cached.
    if [[ "$cargo_build_exit_code" -ne 0 && ${#cargo_offline_args[@]} -gt 0 ]] && grep -q -- "--offline" "$cargo_output_file"; then
        cargo_offline_args=()
        : > "$cargo_output_file"
        if (cd "$rust_dir" && CARGO_TARGET_DIR="$cargo_target_dir" RUSTFLAGS="-A warnings -C opt-level=0 -C debuginfo=0" cargo build >"$cargo_output_file" 2>&1); then
            cargo_build_exit_code=0
        else
            cargo_build_exit_code=$?
        fi
    fi

    if [[ "$cargo_build_exit_code" -ne 0 ]]; then
        if [[ "$remove_cargo_target" = true ]]; then
            rm -rf "$cargo_target_dir"
        fi
        echo ""
        echo "Rust compilation failed:"
        sed "s/^/  /" "$cargo_output_file"
        if [[ "$remove_cargo_output_file" = true ]]; then
            rm -f "$cargo_output_file"
        fi
        return 1
    fi

    local rust_output
    local rust_exit_code
    note_fixture_phase "cargo run"
    : > "$cargo_output_file"
    local stdin_file
    stdin_file=$(fixture_stdin "$test_dir")
    # The program runs in the process prepare_fixture_process set up, which
    # can have its own working directory, so Cargo gets absolute paths.
    local manifest_path
    manifest_path="$(cd "$rust_dir" && pwd)/Cargo.toml"
    cargo_target_dir=$(cd "$cargo_target_dir" && pwd)
    local -a program_args=()
    if [[ -n "${GO2RUST_TEST_RAW_ARG+x}" ]]; then
        program_args=(-- "$GO2RUST_TEST_RAW_ARG")
    fi
    if run_fixture_process "$test_dir" env CARGO_TARGET_DIR="$cargo_target_dir" RUSTFLAGS="-A warnings -C opt-level=0 -C debuginfo=0" cargo "${cargo_offline_args[@]}" run --quiet --manifest-path "$manifest_path" "${program_args[@]}" >"$cargo_output_file" 2>&1 < "$stdin_file"; then
        rust_exit_code=0
    else
        rust_exit_code=$?
    fi
    rust_output=$(cat "$cargo_output_file")

    if [[ "$remove_cargo_target" = true ]]; then
        rm -rf "$cargo_target_dir"
    fi
    
    local expected_exit_status="${GO2RUST_TEST_EXIT_STATUS:-0}"
    if [[ "$expected_exit_status" -ne 0 && "$rust_exit_code" -eq "$expected_exit_status" ]]; then
        rust_output=$(strip_go_panic_trace "$rust_output")
    elif [[ "$rust_exit_code" -ne "$expected_exit_status" ]]; then
        echo ""
        if [[ "$expected_exit_status" -ne 0 ]]; then
            echo "Rust program exited with status $rust_exit_code, not $expected_exit_status:"
        else
            echo "Rust execution failed:"
        fi
        indent_lines "$rust_output"
        if [[ "$remove_cargo_output_file" = true ]]; then
            rm -f "$cargo_output_file"
        fi
        return 1
    fi
    if [[ "$remove_cargo_output_file" = true ]]; then
        rm -f "$cargo_output_file"
    fi
    
    # Compare outputs with smart map comparison
    if ! compare_outputs "$go_output" "$rust_output"; then
        echo ""
        echo "Output mismatch:"
        echo "Go output:"
        echo "$go_output"
        echo ""
        echo "Rust output:"
        echo "$rust_output"
        return 1
    fi
    
    return 0
}


run_test() {
    local test_dir="$1"
    local timeout="${TEST_TOTAL_TIMEOUT:-900s}"
    local kill_after="${TEST_TIMEOUT_KILL_AFTER:-5s}"

    # Export the helper functions so they're available in the subshell
    export -f run_transpile_and_compare
    export -f strip_go_panic_trace
    export -f fixture_stdin
    export -f compare_outputs
    export -f note_fixture_phase
    export -f fixture_config_value
    export -f fixture_timeout
    export -f indent_lines
    export -f decode_fixture_hex
    export -f prepare_fixture_process
    export -f run_fixture_process
    export -f run_go_fixture

    local phase_file
    phase_file=$(mktemp "${TMPDIR:-/tmp}/go2rust-test-phase.XXXXXX")
    local phase_detail_file
    phase_detail_file=$(mktemp "${TMPDIR:-/tmp}/go2rust-cargo-output.XXXXXX")

    # Run the entire test with timeout
    local exit_code=0
    if timeout -k "$kill_after" "$timeout" bash tests/support/run_fixture.sh "$test_dir" "$phase_file" "$phase_detail_file"; then
        exit_code=0
    else
        exit_code=$?
    fi
    if [[ "$exit_code" -eq "$GO2RUST_TEST_SKIP_STATUS" ]]; then
        skip_fixture "$phase_file" "$phase_detail_file"
    fi
    if [[ "$exit_code" -ne 0 ]]; then
        if [[ "$exit_code" -eq 124 ]]; then
            report_fixture_timeout "$timeout" "$phase_file" "$phase_detail_file"
        fi
        rm -f "$phase_file" "$phase_detail_file"
        return 1
    fi
    rm -f "$phase_file" "$phase_detail_file"
    
    return 0
}

run_xfail_test() {
    local test_dir="$1"
    local test_name
    test_name=$(basename "$test_dir")
    local timeout="${TEST_TOTAL_TIMEOUT:-900s}"
    local kill_after="${TEST_TIMEOUT_KILL_AFTER:-5s}"
    
    # Export the helper functions so they're available in the subshell
    export -f run_transpile_and_compare
    export -f strip_go_panic_trace
    export -f fixture_stdin
    export -f compare_outputs
    export -f note_fixture_phase
    export -f fixture_config_value
    export -f fixture_timeout
    export -f indent_lines
    export -f decode_fixture_hex
    export -f prepare_fixture_process
    export -f run_fixture_process
    export -f run_go_fixture

    local phase_file
    phase_file=$(mktemp "${TMPDIR:-/tmp}/go2rust-test-phase.XXXXXX")
    local phase_detail_file
    phase_detail_file=$(mktemp "${TMPDIR:-/tmp}/go2rust-cargo-output.XXXXXX")
    
    # Run the entire test with timeout
    local exit_code=0
    if timeout -k "$kill_after" "$timeout" bash tests/support/run_xfail_fixture.sh "$test_dir" "$test_name" "$phase_file" "$phase_detail_file"; then
        exit_code=0
    else
        exit_code=$?
    fi
    if [[ "$exit_code" -eq "$GO2RUST_TEST_SKIP_STATUS" ]]; then
        skip_fixture "$phase_file" "$phase_detail_file"
    fi
    if [[ "$exit_code" -ne 0 ]]; then
        if [[ "$exit_code" -eq 124 ]]; then
            report_fixture_timeout "$timeout" "$phase_file" "$phase_detail_file"
        elif [[ "$exit_code" -eq 2 ]]; then
            # Compilation failure or other problem in the Go code itself- this is a real error for XFAIL tests
            rm -f "$phase_file" "$phase_detail_file"
            return 1
        fi
        rm -f "$phase_file" "$phase_detail_file"
        # Other failures are expected for XFAIL
        # But if we're running specific tests (not all tests), fail so we see the output
        if [[ "${SHOW_XFAIL_ERRORS:-false}" = "true" ]]; then
            return 1
        fi
        return 0
    else
        rm -f "$phase_file" "$phase_detail_file"
        if [[ "${GO2RUST_TEST_TRANSPILE_ONLY:-0}" = "1" ]]; then
            return 0
        fi
        # Test passed - promote it!
        echo "🎉 Promoting XFAIL test '$test_name' - it now passes!"
        mv "$test_dir" "tests/"
        return 0
    fi
}


# BEGIN GENERATED TESTS - DO NOT EDIT
@test "a_select_case_that_panics_is_recovered" {
    run_test "tests/a_select_case_that_panics_is_recovered"
}

@test "address_assigned_to_empty_interface" {
    run_test "tests/address_assigned_to_empty_interface"
}

@test "address_of_fields_and_elements" {
    run_test "tests/address_of_fields_and_elements"
}

@test "address_of_pointer_argument" {
    run_test "tests/address_of_pointer_argument"
}

@test "address_of_stdlib_struct_literal" {
    run_test "tests/address_of_stdlib_struct_literal"
}

@test "advanced_control_flow" {
    run_test "tests/advanced_control_flow"
}

@test "alias_collection_literals" {
    run_test "tests/alias_collection_literals"
}

@test "alias_collection_literals_goroutines" {
    run_test "tests/alias_collection_literals_goroutines"
}

@test "alias_of_defined_scalar_types" {
    run_test "tests/alias_of_defined_scalar_types"
}

@test "aliasing_mutation" {
    run_test "tests/aliasing_mutation"
}

@test "anon_interface_type_switch" {
    run_test "tests/anon_interface_type_switch"
}

@test "anonymous_interface_types" {
    run_test "tests/anonymous_interface_types"
}

@test "anonymous_struct_embedded_global" {
    run_test "tests/anonymous_struct_embedded_global"
}

@test "anonymous_structs_basic" {
    run_test "tests/anonymous_structs_basic"
}

@test "anonymous_structs_functions" {
    run_test "tests/anonymous_structs_functions"
}

@test "anonymous_structs_in_interfaces" {
    run_test "tests/anonymous_structs_in_interfaces"
}

@test "anonymous_structs_in_interfaces_goroutines" {
    run_test "tests/anonymous_structs_in_interfaces_goroutines"
}

@test "anonymous_structs_nested" {
    run_test "tests/anonymous_structs_nested"
}

@test "anonymous_structs_positional" {
    run_test "tests/anonymous_structs_positional"
}

@test "any_alias_slice_literal" {
    run_test "tests/any_alias_slice_literal"
}

@test "any_alias_slice_literal_goroutines" {
    run_test "tests/any_alias_slice_literal_goroutines"
}

@test "any_array_zero_values" {
    run_test "tests/any_array_zero_values"
}

@test "any_array_zero_values_goroutines" {
    run_test "tests/any_array_zero_values_goroutines"
}

@test "any_boxed_reference_types" {
    run_test "tests/any_boxed_reference_types"
}

@test "any_boxed_types_in_second_file" {
    run_test "tests/any_boxed_types_in_second_file"
}

@test "any_constant_conversion_types" {
    run_test "tests/any_constant_conversion_types"
}

@test "any_constant_conversion_types_goroutines" {
    run_test "tests/any_constant_conversion_types_goroutines"
}

@test "any_field_handle_reuse" {
    run_test "tests/any_field_handle_reuse"
}

@test "any_fields_read_through_pointers_into_calls" {
    run_test "tests/any_fields_read_through_pointers_into_calls"
}

@test "any_fields_read_through_pointers_into_calls_goroutines" {
    run_test "tests/any_fields_read_through_pointers_into_calls_goroutines"
}

@test "any_fixed_array_copy" {
    run_test "tests/any_fixed_array_copy"
}

@test "any_function_local_struct" {
    run_test "tests/any_function_local_struct"
}

@test "any_function_local_struct_goroutines" {
    run_test "tests/any_function_local_struct_goroutines"
}

@test "any_interface_static_assertion" {
    run_test "tests/any_interface_static_assertion"
}

@test "any_literal_constants" {
    run_test "tests/any_literal_constants"
}

@test "any_literal_constants_goroutines" {
    run_test "tests/any_literal_constants_goroutines"
}

@test "any_map_in_interface" {
    run_test "tests/any_map_in_interface"
}

@test "any_map_in_interface_goroutines" {
    run_test "tests/any_map_in_interface_goroutines"
}

@test "any_map_keys" {
    run_test "tests/any_map_keys"
}

@test "any_map_keys_across_packages" {
    run_test "tests/any_map_keys_across_packages"
}

@test "any_map_keys_goroutines" {
    run_test "tests/any_map_keys_goroutines"
}

@test "any_map_of_slices" {
    run_test "tests/any_map_of_slices"
}

@test "any_map_of_slices_goroutines" {
    run_test "tests/any_map_of_slices_goroutines"
}

@test "any_map_read_copy" {
    run_test "tests/any_map_read_copy"
}

@test "any_map_read_copy_goroutines" {
    run_test "tests/any_map_read_copy_goroutines"
}

@test "any_named_return_zero" {
    run_test "tests/any_named_return_zero"
}

@test "any_selector_return" {
    run_test "tests/any_selector_return"
}

@test "any_slice_asserted_into_any_slice_literal" {
    run_test "tests/any_slice_asserted_into_any_slice_literal"
}

@test "any_slice_assertions_used_directly" {
    run_test "tests/any_slice_assertions_used_directly"
}

@test "any_slice_assertions_used_directly_goroutines" {
    run_test "tests/any_slice_assertions_used_directly_goroutines"
}

@test "any_slice_element_comma_ok" {
    run_test "tests/any_slice_element_comma_ok"
}

@test "any_slice_element_comma_ok_goroutines" {
    run_test "tests/any_slice_element_comma_ok_goroutines"
}

@test "any_slice_element_copy" {
    run_test "tests/any_slice_element_copy"
}

@test "any_slice_element_copy_goroutines" {
    run_test "tests/any_slice_element_copy_goroutines"
}

@test "any_slice_element_evaluation_order" {
    run_test "tests/any_slice_element_evaluation_order"
}

@test "any_slice_element_evaluation_order_goroutines" {
    run_test "tests/any_slice_element_evaluation_order_goroutines"
}

@test "any_slice_element_of_slice_of_any_slices" {
    run_test "tests/any_slice_element_of_slice_of_any_slices"
}

@test "any_slice_element_swaps" {
    run_test "tests/any_slice_element_swaps"
}

@test "any_slice_element_swaps_goroutines" {
    run_test "tests/any_slice_element_swaps_goroutines"
}

@test "any_slice_element_values" {
    run_test "tests/any_slice_element_values"
}

@test "any_slice_element_values_goroutines" {
    run_test "tests/any_slice_element_values_goroutines"
}

@test "any_slice_handle_assertions" {
    run_test "tests/any_slice_handle_assertions"
}

@test "any_slice_handle_assertions_goroutines" {
    run_test "tests/any_slice_handle_assertions_goroutines"
}

@test "any_slice_index_assign_concrete" {
    run_test "tests/any_slice_index_assign_concrete"
}

@test "any_slice_index_nil_bounds" {
    run_test "tests/any_slice_index_nil_bounds"
}

@test "any_slice_literal_values" {
    run_test "tests/any_slice_literal_values"
}

@test "any_slice_literal_values_goroutines" {
    run_test "tests/any_slice_literal_values_goroutines"
}

@test "any_slice_printed_by_another_package" {
    run_test "tests/any_slice_printed_by_another_package"
}

@test "any_slice_range_late_read" {
    run_test "tests/any_slice_range_late_read"
}

@test "any_slice_range_late_read_goroutines" {
    run_test "tests/any_slice_range_late_read_goroutines"
}

@test "any_slice_shares_its_array" {
    run_test "tests/any_slice_shares_its_array"
}

@test "any_slice_shares_its_array_goroutines" {
    run_test "tests/any_slice_shares_its_array_goroutines"
}

@test "any_struct_empty_literal" {
    run_test "tests/any_struct_empty_literal"
}

@test "any_struct_equality" {
    run_test "tests/any_struct_equality"
}

@test "any_struct_equality_goroutines" {
    run_test "tests/any_struct_equality_goroutines"
}

@test "any_struct_field_from_any" {
    run_test "tests/any_struct_field_from_any"
}

@test "any_type_conversion" {
    run_test "tests/any_type_conversion"
}

@test "append_copy_from_byte_sequence_type_param" {
    run_test "tests/append_copy_from_byte_sequence_type_param"
}

@test "append_function_slice_field" {
    run_test "tests/append_function_slice_field"
}

@test "append_growth_copies_struct_elements" {
    run_test "tests/append_growth_copies_struct_elements"
}

@test "append_growth_copies_struct_elements_goroutines" {
    run_test "tests/append_growth_copies_struct_elements_goroutines"
}

@test "append_interface_value" {
    run_test "tests/append_interface_value"
}

@test "append_interface_value_goroutines" {
    run_test "tests/append_interface_value_goroutines"
}

@test "append_named_slice_literal_type_name" {
    run_test "tests/append_named_slice_literal_type_name"
}

@test "append_nil_selector_slice_expansion" {
    run_test "tests/append_nil_selector_slice_expansion"
}

@test "append_nil_to_nested_slice" {
    run_test "tests/append_nil_to_nested_slice"
}

@test "append_nothing_keeps_nil" {
    run_test "tests/append_nothing_keeps_nil"
}

@test "append_nothing_keeps_nil_goroutines" {
    run_test "tests/append_nothing_keeps_nil_goroutines"
}

@test "append_result_is_a_new_header" {
    run_test "tests/append_result_is_a_new_header"
}

@test "append_result_is_a_new_header_goroutines" {
    run_test "tests/append_result_is_a_new_header_goroutines"
}

@test "append_selector_slice_expansion" {
    run_test "tests/append_selector_slice_expansion"
}

@test "append_slice_element" {
    run_test "tests/append_slice_element"
}

@test "append_slice_expansion" {
    run_test "tests/append_slice_expansion"
}

@test "append_slices_clip_selector_field" {
    run_test "tests/append_slices_clip_selector_field"
}

@test "append_string_to_bytes" {
    run_test "tests/append_string_to_bytes"
}

@test "append_with_no_values" {
    run_test "tests/append_with_no_values"
}

@test "append_with_no_values_goroutines" {
    run_test "tests/append_with_no_values_goroutines"
}

@test "appended_interface_copies" {
    run_test "tests/appended_interface_copies"
}

@test "appended_interface_copies_goroutines" {
    run_test "tests/appended_interface_copies_goroutines"
}

@test "arguments_are_copies" {
    run_test "tests/arguments_are_copies"
}

@test "arguments_are_copies_goroutines" {
    run_test "tests/arguments_are_copies_goroutines"
}

@test "array_element_pointer_into_ranging_callee" {
    run_test "tests/array_element_pointer_into_ranging_callee"
}

@test "array_key_map_value_string_reads_map" {
    run_test "tests/array_key_map_value_string_reads_map"
}

@test "array_literals_leave_missing_elements_zero" {
    run_test "tests/array_literals_leave_missing_elements_zero"
}

@test "array_map_keys" {
    run_test "tests/array_map_keys"
}

@test "array_map_keys_goroutines" {
    run_test "tests/array_map_keys_goroutines"
}

@test "array_pointer_deref_slice" {
    run_test "tests/array_pointer_deref_slice"
}

@test "array_pointer_deref_slice_goroutines" {
    run_test "tests/array_pointer_deref_slice_goroutines"
}

@test "array_rows_assigned_and_copied" {
    run_test "tests/array_rows_assigned_and_copied"
}

@test "array_rows_assigned_and_copied_goroutines" {
    run_test "tests/array_rows_assigned_and_copied_goroutines"
}

@test "array_slice_function_result_goroutines" {
    run_test "tests/array_slice_function_result_goroutines"
}

@test "array_slice_shares_backing" {
    run_test "tests/array_slice_shares_backing"
}

@test "array_slice_shares_backing_goroutines" {
    run_test "tests/array_slice_shares_backing_goroutines"
}

@test "array_slice_shares_elements" {
    run_test "tests/array_slice_shares_elements"
}

@test "array_slice_shares_elements_goroutines" {
    run_test "tests/array_slice_shares_elements_goroutines"
}

@test "arrays_basic" {
    run_test "tests/arrays_basic"
}

@test "arrays_boxed_into_interfaces" {
    run_test "tests/arrays_boxed_into_interfaces"
}

@test "arrays_of_any_boxed_into_interfaces" {
    run_test "tests/arrays_of_any_boxed_into_interfaces"
}

@test "arrays_of_any_boxed_into_interfaces_goroutines" {
    run_test "tests/arrays_of_any_boxed_into_interfaces_goroutines"
}

@test "arrays_of_any_in_structs" {
    run_test "tests/arrays_of_any_in_structs"
}

@test "arrays_received_from_channels_printed" {
    run_test "tests/arrays_received_from_channels_printed"
}

@test "arrays_received_from_channels_printed_goroutines" {
    run_test "tests/arrays_received_from_channels_printed_goroutines"
}

@test "asserted_collections_shared" {
    run_test "tests/asserted_collections_shared"
}

@test "asserted_collections_shared_goroutines" {
    run_test "tests/asserted_collections_shared_goroutines"
}

@test "asserted_values_in_interfaces" {
    run_test "tests/asserted_values_in_interfaces"
}

@test "asserted_values_in_interfaces_goroutines" {
    run_test "tests/asserted_values_in_interfaces_goroutines"
}

@test "assign_through_interface_pointer" {
    run_test "tests/assign_through_interface_pointer"
}

@test "assign_through_interface_pointer_goroutines" {
    run_test "tests/assign_through_interface_pointer_goroutines"
}

@test "atomic_add_int64_deltas" {
    run_test "tests/atomic_add_int64_deltas"
}

@test "atomic_add_int64_deltas_goroutines" {
    run_test "tests/atomic_add_int64_deltas_goroutines"
}

@test "atomic_and_or_return_the_old_value" {
    run_test "tests/atomic_and_or_return_the_old_value"
}

@test "atomic_captured_element_pointers" {
    run_test "tests/atomic_captured_element_pointers"
}

@test "atomic_captured_element_pointers_goroutines" {
    run_test "tests/atomic_captured_element_pointers_goroutines"
}

@test "atomic_element_pointers_goroutines" {
    run_test "tests/atomic_element_pointers_goroutines"
}

@test "atomic_integer_operations" {
    run_test "tests/atomic_integer_operations"
}

@test "atomic_integer_operations_goroutines" {
    run_test "tests/atomic_integer_operations_goroutines"
}

@test "atomic_operations" {
    run_test "tests/atomic_operations"
}

@test "atomic_typed_counters" {
    run_test "tests/atomic_typed_counters"
}

@test "atomic_typed_counters_plain" {
    run_test "tests/atomic_typed_counters_plain"
}

@test "atomic_value_copies_and_type_checks" {
    run_test "tests/atomic_value_copies_and_type_checks"
}

@test "atomic_value_copies_interface_values" {
    run_test "tests/atomic_value_copies_interface_values"
}

@test "atomic_value_copies_interface_values_goroutines" {
    run_test "tests/atomic_value_copies_interface_values_goroutines"
}

@test "atomic_value_stores_channels" {
    run_test "tests/atomic_value_stores_channels"
}

@test "base64_binary_and_path_from_source" {
    run_test "tests/base64_binary_and_path_from_source"
}

@test "base64_encoding" {
    run_test "tests/base64_encoding"
}

@test "binary_operands_read_after_calls" {
    run_test "tests/binary_operands_read_after_calls"
}

@test "binary_operands_read_after_calls_goroutines" {
    run_test "tests/binary_operands_read_after_calls_goroutines"
}

@test "blank_assignment_of_nil_values" {
    run_test "tests/blank_assignment_of_nil_values"
}

@test "blank_assignment_of_nil_values_goroutines" {
    run_test "tests/blank_assignment_of_nil_values_goroutines"
}

@test "blank_function_name" {
    run_test "tests/blank_function_name"
}

@test "blank_identifier" {
    run_test "tests/blank_identifier"
}

@test "blank_identifier_simple" {
    run_test "tests/blank_identifier_simple"
}

@test "blank_imports_side_effects" {
    run_test "tests/blank_imports_side_effects"
}

@test "blank_methods" {
    run_test "tests/blank_methods"
}

@test "blank_methods_goroutines" {
    run_test "tests/blank_methods_goroutines"
}

@test "blank_multi_assignment_discard" {
    run_test "tests/blank_multi_assignment_discard"
}

@test "blank_named_result_defer" {
    run_test "tests/blank_named_result_defer"
}

@test "blank_named_result_explicit_defer" {
    run_test "tests/blank_named_result_explicit_defer"
}

@test "blank_named_return" {
    run_test "tests/blank_named_return"
}

@test "blank_package_variable_initializers" {
    run_test "tests/blank_package_variable_initializers"
}

@test "blank_parallel_assignments_of_nil_values" {
    run_test "tests/blank_parallel_assignments_of_nil_values"
}

@test "blank_parallel_assignments_of_nil_values_goroutines" {
    run_test "tests/blank_parallel_assignments_of_nil_values_goroutines"
}

@test "blank_range_over_any_slices" {
    run_test "tests/blank_range_over_any_slices"
}

@test "blank_range_over_any_slices_goroutines" {
    run_test "tests/blank_range_over_any_slices_goroutines"
}

@test "blank_struct_fields_compare" {
    run_test "tests/blank_struct_fields_compare"
}

@test "blank_type_declarations" {
    run_test "tests/blank_type_declarations"
}

@test "boxed_element_copies" {
    run_test "tests/boxed_element_copies"
}

@test "boxed_element_copies_goroutines" {
    run_test "tests/boxed_element_copies_goroutines"
}

@test "break_loop_inside_switch" {
    run_test "tests/break_loop_inside_switch"
}

@test "buffered_channel_blocked_send_admitted" {
    run_test "tests/buffered_channel_blocked_send_admitted"
}

@test "bufio_reads_files" {
    run_test "tests/bufio_reads_files"
}

@test "build_package_stub" {
    run_test "tests/build_package_stub"
}

@test "builtin_functions" {
    run_test "tests/builtin_functions"
}

@test "builtin_min_max" {
    run_test "tests/builtin_min_max"
}

@test "builtin_min_max_named_and_nan" {
    run_test "tests/builtin_min_max_named_and_nan"
}

@test "builtin_min_max_on_named_receivers" {
    run_test "tests/builtin_min_max_on_named_receivers"
}

@test "builtin_min_max_on_named_receivers_goroutines" {
    run_test "tests/builtin_min_max_on_named_receivers_goroutines"
}

@test "builtin_print_floats" {
    run_test "tests/builtin_print_floats"
}

@test "builtin_print_references" {
    run_test "tests/builtin_print_references"
}

@test "builtin_print_references_goroutines" {
    run_test "tests/builtin_print_references_goroutines"
}

@test "builtins_with_many_operands" {
    run_test "tests/builtins_with_many_operands"
}

@test "byte_char_comparisons" {
    run_test "tests/byte_char_comparisons"
}

@test "byte_const_field_assignment" {
    run_test "tests/byte_const_field_assignment"
}

@test "byte_slice_char_assign" {
    run_test "tests/byte_slice_char_assign"
}

@test "byte_slice_conversions_of_byte_slices" {
    run_test "tests/byte_slice_conversions_of_byte_slices"
}

@test "byte_slice_from_global_array_field" {
    run_test "tests/byte_slice_from_global_array_field"
}

@test "byte_slices_compared_as_strings" {
    run_test "tests/byte_slices_compared_as_strings"
}

@test "byte_slices_compared_as_strings_goroutines" {
    run_test "tests/byte_slices_compared_as_strings_goroutines"
}

@test "byte_slices_of_receiver_string_fields" {
    run_test "tests/byte_slices_of_receiver_string_fields"
}

@test "byte_slices_of_receiver_string_fields_goroutines" {
    run_test "tests/byte_slices_of_receiver_string_fields_goroutines"
}

@test "byte_tables_and_named_byte_slices" {
    run_test "tests/byte_tables_and_named_byte_slices"
}

@test "bytes_buffer_zero_value" {
    run_test "tests/bytes_buffer_zero_value"
}

@test "call_argument_len_of_written_slice" {
    run_test "tests/call_argument_len_of_written_slice"
}

@test "call_arguments_in_go_order" {
    run_test "tests/call_arguments_in_go_order"
}

@test "call_arguments_read_what_the_callee_writes" {
    run_test "tests/call_arguments_read_what_the_callee_writes"
}

@test "call_arguments_read_what_the_callee_writes_goroutines" {
    run_test "tests/call_arguments_read_what_the_callee_writes_goroutines"
}

@test "cap_of_dereferenced_slice_pointers" {
    run_test "tests/cap_of_dereferenced_slice_pointers"
}

@test "cap_of_dereferenced_slice_pointers_goroutines" {
    run_test "tests/cap_of_dereferenced_slice_pointers_goroutines"
}

@test "cap_of_pointers_to_arrays" {
    run_test "tests/cap_of_pointers_to_arrays"
}

@test "cap_of_pointers_to_arrays_goroutines" {
    run_test "tests/cap_of_pointers_to_arrays_goroutines"
}

@test "cap_struct_slice_field" {
    run_test "tests/cap_struct_slice_field"
}

@test "captured_rebound_channels" {
    run_test "tests/captured_rebound_channels"
}

@test "case_colliding_field_import_alias" {
    run_test "tests/case_colliding_field_import_alias"
}

@test "case_colliding_field_names" {
    run_test "tests/case_colliding_field_names"
}

@test "case_colliding_field_names_dependency" {
    run_test "tests/case_colliding_field_names_dependency"
}

@test "case_colliding_field_names_goroutines" {
    run_test "tests/case_colliding_field_names_goroutines"
}

@test "case_table_lookup_with_named_arrays" {
    run_test "tests/case_table_lookup_with_named_arrays"
}

@test "case_table_lookup_with_named_arrays_goroutines" {
    run_test "tests/case_table_lookup_with_named_arrays_goroutines"
}

@test "chan_any_values" {
    run_test "tests/chan_any_values"
}

@test "channel_arguments_from_collections" {
    run_test "tests/channel_arguments_from_collections"
}

@test "channel_buffering" {
    run_test "tests/channel_buffering"
}

@test "channel_close_and_select_semantics" {
    run_test "tests/channel_close_and_select_semantics"
}

@test "channel_collection_copy_semantics" {
    run_test "tests/channel_collection_copy_semantics"
}

@test "channel_error_values" {
    run_test "tests/channel_error_values"
}

@test "channel_fields_assigned_from_channel_fields" {
    run_test "tests/channel_fields_assigned_from_channel_fields"
}

@test "channel_fields_assigned_from_channel_fields_goroutines" {
    run_test "tests/channel_fields_assigned_from_channel_fields_goroutines"
}

@test "channel_from_call_in_package_global" {
    run_test "tests/channel_from_call_in_package_global"
}

@test "channel_handle_copies" {
    run_test "tests/channel_handle_copies"
}

@test "channel_interface_events" {
    run_test "tests/channel_interface_events"
}

@test "channel_interface_values" {
    run_test "tests/channel_interface_values"
}

@test "channel_nil_and_closed_operations" {
    run_test "tests/channel_nil_and_closed_operations"
}

@test "channel_of_map_handles" {
    run_test "tests/channel_of_map_handles"
}

@test "channel_of_map_handles_more_targets" {
    run_test "tests/channel_of_map_handles_more_targets"
}

@test "channel_of_map_handles_more_targets_goroutines" {
    run_test "tests/channel_of_map_handles_more_targets_goroutines"
}

@test "channel_of_map_handles_receive_targets" {
    run_test "tests/channel_of_map_handles_receive_targets"
}

@test "channel_of_map_handles_receive_uses" {
    run_test "tests/channel_of_map_handles_receive_uses"
}

@test "channel_parameters_through_values" {
    run_test "tests/channel_parameters_through_values"
}

@test "channel_pipeline_call_results" {
    run_test "tests/channel_pipeline_call_results"
}

@test "channel_pointer_send" {
    run_test "tests/channel_pointer_send"
}

@test "channel_range_values_changed_in_their_bodies" {
    run_test "tests/channel_range_values_changed_in_their_bodies"
}

@test "channel_range_values_changed_in_their_bodies_goroutines" {
    run_test "tests/channel_range_values_changed_in_their_bodies_goroutines"
}

@test "channel_receive_closed" {
    run_test "tests/channel_receive_closed"
}

@test "channel_send_nested_shadow" {
    run_test "tests/channel_send_nested_shadow"
}

@test "channel_send_range_value" {
    run_test "tests/channel_send_range_value"
}

@test "channel_send_rust_keyword" {
    run_test "tests/channel_send_rust_keyword"
}

@test "channel_send_shadowed_identifiers" {
    run_test "tests/channel_send_shadowed_identifiers"
}

@test "channel_sends_of_package_constants" {
    run_test "tests/channel_sends_of_package_constants"
}

@test "channel_slice_and_map_values" {
    run_test "tests/channel_slice_and_map_values"
}

@test "channel_slice_and_map_values_workers" {
    run_test "tests/channel_slice_and_map_values_workers"
}

@test "channel_struct_fields" {
    run_test "tests/channel_struct_fields"
}

@test "channel_struct_fields_between_goroutines" {
    run_test "tests/channel_struct_fields_between_goroutines"
}

@test "channel_sync" {
    run_test "tests/channel_sync"
}

@test "channels_basic" {
    run_test "tests/channels_basic"
}

@test "channels_held_in_interfaces" {
    run_test "tests/channels_held_in_interfaces"
}

@test "channels_of_named_types" {
    run_test "tests/channels_of_named_types"
}

@test "channels_of_named_types_goroutines" {
    run_test "tests/channels_of_named_types_goroutines"
}

@test "channels_print_as_addresses" {
    run_test "tests/channels_print_as_addresses"
}

@test "channels_simple" {
    run_test "tests/channels_simple"
}

@test "channels_stored_in_slices_and_arrays" {
    run_test "tests/channels_stored_in_slices_and_arrays"
}

@test "characters_as_they_are_written" {
    run_test "tests/characters_as_they_are_written"
}

@test "clear_slices_of_arrays" {
    run_test "tests/clear_slices_of_arrays"
}

@test "clear_slices_of_arrays_goroutines" {
    run_test "tests/clear_slices_of_arrays_goroutines"
}

@test "closure_append_pointer_capture" {
    run_test "tests/closure_append_pointer_capture"
}

@test "closure_assigned_through_captured_pointer" {
    run_test "tests/closure_assigned_through_captured_pointer"
}

@test "closure_captures_block_local" {
    run_test "tests/closure_captures_block_local"
}

@test "closure_map_assignment_capture" {
    run_test "tests/closure_map_assignment_capture"
}

@test "closure_rebound_handle_capture" {
    run_test "tests/closure_rebound_handle_capture"
}

@test "closure_receiver_func_param_fnmut" {
    run_test "tests/closure_receiver_func_param_fnmut"
}

@test "closure_slice_assignment_capture" {
    run_test "tests/closure_slice_assignment_capture"
}

@test "closure_struct_literal_field_keys" {
    run_test "tests/closure_struct_literal_field_keys"
}

@test "closures_and_defers_capture_values" {
    run_test "tests/closures_and_defers_capture_values"
}

@test "closures_and_defers_capture_values_goroutines" {
    run_test "tests/closures_and_defers_capture_values_goroutines"
}

@test "closures_basic" {
    run_test "tests/closures_basic"
}

@test "closures_capturing_any_range_values" {
    run_test "tests/closures_capturing_any_range_values"
}

@test "closures_capturing_any_range_values_goroutines" {
    run_test "tests/closures_capturing_any_range_values_goroutines"
}

@test "closures_rebind_captured_handles" {
    run_test "tests/closures_rebind_captured_handles"
}

@test "closures_rebind_captured_handles_goroutines" {
    run_test "tests/closures_rebind_captured_handles_goroutines"
}

@test "closures_sharing_a_variable" {
    run_test "tests/closures_sharing_a_variable"
}

@test "closures_sharing_a_variable_goroutines" {
    run_test "tests/closures_sharing_a_variable_goroutines"
}

@test "comma_ok_assert_imported_interface_field" {
    run_test "tests/comma_ok_assert_imported_interface_field"
}

@test "comma_ok_receive_target_order" {
    run_test "tests/comma_ok_receive_target_order"
}

@test "comma_ok_receive_target_order_goroutines" {
    run_test "tests/comma_ok_receive_target_order_goroutines"
}

@test "comment_complex" {
    run_test "tests/comment_complex"
}

@test "comment_preservation" {
    run_test "tests/comment_preservation"
}

@test "complements_of_defined_integers" {
    run_test "tests/complements_of_defined_integers"
}

@test "complements_of_defined_integers_goroutines" {
    run_test "tests/complements_of_defined_integers_goroutines"
}

@test "complex_constant_literals" {
    run_test "tests/complex_constant_literals"
}

@test "complex_constants_and_parts" {
    run_test "tests/complex_constants_and_parts"
}

@test "complex_expressions" {
    run_test "tests/complex_expressions"
}

@test "complex_named_constants" {
    run_test "tests/complex_named_constants"
}

@test "complex_numbers_and_math_cmplx" {
    run_test "tests/complex_numbers_and_math_cmplx"
}

@test "complex_parts_of_arithmetic" {
    run_test "tests/complex_parts_of_arithmetic"
}

@test "complex_print_formatting" {
    run_test "tests/complex_print_formatting"
}

@test "complex_print_formatting_goroutines" {
    run_test "tests/complex_print_formatting_goroutines"
}

@test "complex_values_in_interfaces" {
    run_test "tests/complex_values_in_interfaces"
}

@test "complex_values_in_interfaces_goroutines" {
    run_test "tests/complex_values_in_interfaces_goroutines"
}

@test "compound_assign_len_int" {
    run_test "tests/compound_assign_len_int"
}

@test "compound_assign_scope_reuse" {
    run_test "tests/compound_assign_scope_reuse"
}

@test "compound_assign_through_element_pointers" {
    run_test "tests/compound_assign_through_element_pointers"
}

@test "compound_assign_through_element_pointers_goroutines" {
    run_test "tests/compound_assign_through_element_pointers_goroutines"
}

@test "compound_assign_through_package_pointer" {
    run_test "tests/compound_assign_through_package_pointer"
}

@test "compound_assign_through_package_pointer_goroutines" {
    run_test "tests/compound_assign_through_package_pointer_goroutines"
}

@test "compound_assign_wrapped_call" {
    run_test "tests/compound_assign_wrapped_call"
}

@test "compound_assignments" {
    run_test "tests/compound_assignments"
}

@test "concatenated_strings_indexed_and_sliced" {
    run_test "tests/concatenated_strings_indexed_and_sliced"
}

@test "concatenated_strings_indexed_and_sliced_goroutines" {
    run_test "tests/concatenated_strings_indexed_and_sliced_goroutines"
}

@test "concrete_error_call_argument" {
    run_test "tests/concrete_error_call_argument"
}

@test "concrete_errors_for_error_parameters" {
    run_test "tests/concrete_errors_for_error_parameters"
}

@test "concrete_reassigned_to_interface_var" {
    run_test "tests/concrete_reassigned_to_interface_var"
}

@test "concurrency_patterns" {
    run_test "tests/concurrency_patterns"
}

@test "concurrent_address_composite_method" {
    run_test "tests/concurrent_address_composite_method"
}

@test "concurrent_byte_index_or_assign" {
    run_test "tests/concurrent_byte_index_or_assign"
}

@test "concurrent_for_method_len" {
    run_test "tests/concurrent_for_method_len"
}

@test "concurrent_interface_field_global" {
    run_test "tests/concurrent_interface_field_global"
}

@test "concurrent_len_comparison" {
    run_test "tests/concurrent_len_comparison"
}

@test "concurrent_make_pointer_map_keys" {
    run_test "tests/concurrent_make_pointer_map_keys"
}

@test "concurrent_make_pointer_map_values" {
    run_test "tests/concurrent_make_pointer_map_values"
}

@test "concurrent_map_field_alias" {
    run_test "tests/concurrent_map_field_alias"
}

@test "concurrent_multi_return_selector_fields" {
    run_test "tests/concurrent_multi_return_selector_fields"
}

@test "concurrent_named_type_comparisons" {
    run_test "tests/concurrent_named_type_comparisons"
}

@test "concurrent_package_pointer_global" {
    run_test "tests/concurrent_package_pointer_global"
}

@test "concurrent_pointer_map_keys" {
    run_test "tests/concurrent_pointer_map_keys"
}

@test "concurrent_pointer_range_map_append" {
    run_test "tests/concurrent_pointer_range_map_append"
}

@test "concurrent_pointer_receiver_reentrant_method" {
    run_test "tests/concurrent_pointer_receiver_reentrant_method"
}

@test "concurrent_repeated_interface_field_call_args" {
    run_test "tests/concurrent_repeated_interface_field_call_args"
}

@test "concurrent_selector_map_lookup" {
    run_test "tests/concurrent_selector_map_lookup"
}

@test "concurrent_stdlib_map_slice_comma_ok" {
    run_test "tests/concurrent_stdlib_map_slice_comma_ok"
}

@test "concurrent_stdlib_selector_string_compare" {
    run_test "tests/concurrent_stdlib_selector_string_compare"
}

@test "concurrent_string_builder_return" {
    run_test "tests/concurrent_string_builder_return"
}

@test "concurrent_variadic_any_println" {
    run_test "tests/concurrent_variadic_any_println"
}

@test "const_basic" {
    run_test "tests/const_basic"
}

@test "const_case_collision" {
    run_test "tests/const_case_collision"
}

@test "const_integer_call_argument" {
    run_test "tests/const_integer_call_argument"
}

@test "constant_folds_and_complex_parts" {
    run_test "tests/constant_folds_and_complex_parts"
}

@test "constant_switches" {
    run_test "tests/constant_switches"
}

@test "constants_basic" {
    run_test "tests/constants_basic"
}

@test "constants_from_builtins_and_receiver_constants" {
    run_test "tests/constants_from_builtins_and_receiver_constants"
}

@test "constraints_that_unite_constraints" {
    run_test "tests/constraints_that_unite_constraints"
}

@test "container_heap_from_source" {
    run_test "tests/container_heap_from_source"
}

@test "container_list_and_ring" {
    run_test "tests/container_list_and_ring"
}

@test "container_list_and_ring_goroutines" {
    run_test "tests/container_list_and_ring_goroutines"
}

@test "container_list_lru" {
    run_test "tests/container_list_lru"
}

@test "context_err_error_return" {
    run_test "tests/context_err_error_return"
}

@test "context_errors_is_sentinels" {
    run_test "tests/context_errors_is_sentinels"
}

@test "context_struct_display" {
    run_test "tests/context_struct_display"
}

@test "context_usage" {
    run_test "tests/context_usage"
}

@test "context_with_value_keys" {
    run_test "tests/context_with_value_keys"
}

@test "continue_inside_switch_loops" {
    run_test "tests/continue_inside_switch_loops"
}

@test "continue_inside_switch_loops_goroutines" {
    run_test "tests/continue_inside_switch_loops_goroutines"
}

@test "converted_shift_counts" {
    run_test "tests/converted_shift_counts"
}

@test "copy_compound_assign" {
    run_test "tests/copy_compound_assign"
}

@test "copy_from_nil_slice" {
    run_test "tests/copy_from_nil_slice"
}

@test "copy_from_string" {
    run_test "tests/copy_from_string"
}

@test "copy_from_struct_field_slice" {
    run_test "tests/copy_from_struct_field_slice"
}

@test "copy_into_wrapped_slice_field" {
    run_test "tests/copy_into_wrapped_slice_field"
}

@test "copy_overlapping_slices" {
    run_test "tests/copy_overlapping_slices"
}

@test "copy_overlapping_slices_goroutines" {
    run_test "tests/copy_overlapping_slices_goroutines"
}

@test "cross_file_calls_into_main_file" {
    run_test "tests/cross_file_calls_into_main_file"
}

@test "cross_file_debug_derive_inner_any" {
    run_test "tests/cross_file_debug_derive_inner_any"
}

@test "cross_file_error_chain_imports" {
    run_test "tests/cross_file_error_chain_imports"
}

@test "cross_file_error_equality" {
    run_test "tests/cross_file_error_equality"
}

@test "cross_file_func_vars" {
    run_test "tests/cross_file_func_vars"
}

@test "cross_file_function_alias_param" {
    run_test "tests/cross_file_function_alias_param"
}

@test "cross_file_global_init_dependency" {
    run_test "tests/cross_file_global_init_dependency"
}

@test "cross_file_interface_impl" {
    run_test "tests/cross_file_interface_impl"
}

@test "cross_file_interface_typed_const_argument" {
    run_test "tests/cross_file_interface_typed_const_argument"
}

@test "cross_file_lower_const_compound" {
    run_test "tests/cross_file_lower_const_compound"
}

@test "cross_file_maps" {
    run_test "tests/cross_file_maps"
}

@test "cross_file_methods" {
    run_test "tests/cross_file_methods"
}

@test "cross_file_named_integer_call_conversion" {
    run_test "tests/cross_file_named_integer_call_conversion"
}

@test "cross_file_named_integer_const_arguments" {
    run_test "tests/cross_file_named_integer_const_arguments"
}

@test "cross_file_named_uint_const_peers" {
    run_test "tests/cross_file_named_uint_const_peers"
}

@test "cross_file_types" {
    run_test "tests/cross_file_types"
}

@test "cross_file_variadic_any_call" {
    run_test "tests/cross_file_variadic_any_call"
}

@test "crypto_hash" {
    run_test "tests/crypto_hash"
}

@test "crypto_hashes_from_source" {
    run_test "tests/crypto_hashes_from_source"
}

@test "crypto_hashes_from_source_goroutines" {
    run_test "tests/crypto_hashes_from_source_goroutines"
}

@test "crypto_rand_from_source" {
    run_test "tests/crypto_rand_from_source"
}

@test "crypto_rand_from_source_goroutines" {
    run_test "tests/crypto_rand_from_source_goroutines"
}

@test "crypto_sha256_from_source" {
    run_test "tests/crypto_sha256_from_source"
}

@test "current_receiver_selector_pointer_argument" {
    run_test "tests/current_receiver_selector_pointer_argument"
}

@test "current_receiver_selector_struct_field" {
    run_test "tests/current_receiver_selector_struct_field"
}

@test "declared_channel_handles" {
    run_test "tests/declared_channel_handles"
}

@test "declared_slice_elem_pointer" {
    run_test "tests/declared_slice_elem_pointer"
}

@test "defer_and_go_evaluate_func_values_at_the_statement" {
    run_test "tests/defer_and_go_evaluate_func_values_at_the_statement"
}

@test "defer_arguments_evaluated_at_statement" {
    run_test "tests/defer_arguments_evaluated_at_statement"
}

@test "defer_arguments_evaluated_at_statement_goroutines" {
    run_test "tests/defer_arguments_evaluated_at_statement_goroutines"
}

@test "defer_closure_captures_receiver" {
    run_test "tests/defer_closure_captures_receiver"
}

@test "defer_closure_prints_collections" {
    run_test "tests/defer_closure_prints_collections"
}

@test "defer_closure_prints_collections_goroutines" {
    run_test "tests/defer_closure_prints_collections_goroutines"
}

@test "defer_closure_return_scope" {
    run_test "tests/defer_closure_return_scope"
}

@test "defer_copies_slice_header" {
    run_test "tests/defer_copies_slice_header"
}

@test "defer_field_capture_rename" {
    run_test "tests/defer_field_capture_rename"
}

@test "defer_method_named_return_switch" {
    run_test "tests/defer_method_named_return_switch"
}

@test "defer_method_receiver_evaluated_early" {
    run_test "tests/defer_method_receiver_evaluated_early"
}

@test "defer_method_receiver_evaluated_early_goroutines" {
    run_test "tests/defer_method_receiver_evaluated_early_goroutines"
}

@test "defer_named_error_return" {
    run_test "tests/defer_named_error_return"
}

@test "defer_named_return_map_capture" {
    run_test "tests/defer_named_return_map_capture"
}

@test "defer_named_return_switch_default_first" {
    run_test "tests/defer_named_return_switch_default_first"
}

@test "defer_named_return_switch_terminates" {
    run_test "tests/defer_named_return_switch_terminates"
}

@test "defer_named_returns" {
    run_test "tests/defer_named_returns"
}

@test "defer_nested_pointer_field_capture" {
    run_test "tests/defer_nested_pointer_field_capture"
}

@test "defer_return_evaluation_order" {
    run_test "tests/defer_return_evaluation_order"
}

@test "defer_return_evaluation_order_goroutines" {
    run_test "tests/defer_return_evaluation_order_goroutines"
}

@test "defer_select_case" {
    run_test "tests/defer_select_case"
}

@test "defer_statements" {
    run_test "tests/defer_statements"
}

@test "deferred_calls_copy_struct_arguments" {
    run_test "tests/deferred_calls_copy_struct_arguments"
}

@test "deferred_calls_copy_struct_arguments_goroutines" {
    run_test "tests/deferred_calls_copy_struct_arguments_goroutines"
}

@test "deferred_calls_evaluate_their_receiver" {
    run_test "tests/deferred_calls_evaluate_their_receiver"
}

@test "deferred_calls_evaluate_their_receiver_goroutines" {
    run_test "tests/deferred_calls_evaluate_their_receiver_goroutines"
}

@test "deferred_literal_arguments_of_len_and_range_values" {
    run_test "tests/deferred_literal_arguments_of_len_and_range_values"
}

@test "deferred_literal_arguments_of_len_and_range_values_goroutines" {
    run_test "tests/deferred_literal_arguments_of_len_and_range_values_goroutines"
}

@test "deferred_methods_recover_through_interfaces" {
    run_test "tests/deferred_methods_recover_through_interfaces"
}

@test "defined_any_slice_from_dependency" {
    run_test "tests/defined_any_slice_from_dependency"
}

@test "defined_any_slice_from_dependency_goroutines" {
    run_test "tests/defined_any_slice_from_dependency_goroutines"
}

@test "defined_any_slice_values" {
    run_test "tests/defined_any_slice_values"
}

@test "defined_any_slice_values_goroutines" {
    run_test "tests/defined_any_slice_values_goroutines"
}

@test "defined_array_key_fields" {
    run_test "tests/defined_array_key_fields"
}

@test "defined_array_key_fields_goroutines" {
    run_test "tests/defined_array_key_fields_goroutines"
}

@test "defined_array_map_keys" {
    run_test "tests/defined_array_map_keys"
}

@test "defined_array_map_keys_goroutines" {
    run_test "tests/defined_array_map_keys_goroutines"
}

@test "defined_array_of_defined_arrays" {
    run_test "tests/defined_array_of_defined_arrays"
}

@test "defined_array_of_defined_arrays_goroutines" {
    run_test "tests/defined_array_of_defined_arrays_goroutines"
}

@test "defined_array_pointer_elements" {
    run_test "tests/defined_array_pointer_elements"
}

@test "defined_array_rows" {
    run_test "tests/defined_array_rows"
}

@test "defined_array_rows_goroutines" {
    run_test "tests/defined_array_rows_goroutines"
}

@test "defined_arrays_of_any_printed" {
    run_test "tests/defined_arrays_of_any_printed"
}

@test "defined_arrays_of_any_printed_goroutines" {
    run_test "tests/defined_arrays_of_any_printed_goroutines"
}

@test "defined_arrays_passed_by_value" {
    run_test "tests/defined_arrays_passed_by_value"
}

@test "defined_arrays_passed_by_value_goroutines" {
    run_test "tests/defined_arrays_passed_by_value_goroutines"
}

@test "defined_arrays_sliced_and_copied" {
    run_test "tests/defined_arrays_sliced_and_copied"
}

@test "defined_arrays_sliced_and_copied_goroutines" {
    run_test "tests/defined_arrays_sliced_and_copied_goroutines"
}

@test "defined_bool_constants" {
    run_test "tests/defined_bool_constants"
}

@test "defined_bool_constants_goroutines" {
    run_test "tests/defined_bool_constants_goroutines"
}

@test "defined_bool_map_keys" {
    run_test "tests/defined_bool_map_keys"
}

@test "defined_bool_map_keys_goroutines" {
    run_test "tests/defined_bool_map_keys_goroutines"
}

@test "defined_byte_slice_conversions" {
    run_test "tests/defined_byte_slice_conversions"
}

@test "defined_byte_slice_conversions_goroutines" {
    run_test "tests/defined_byte_slice_conversions_goroutines"
}

@test "defined_channel_named_results" {
    run_test "tests/defined_channel_named_results"
}

@test "defined_channel_named_results_goroutines" {
    run_test "tests/defined_channel_named_results_goroutines"
}

@test "defined_channel_types" {
    run_test "tests/defined_channel_types"
}

@test "defined_collection_display" {
    run_test "tests/defined_collection_display"
}

@test "defined_collection_display_goroutines" {
    run_test "tests/defined_collection_display_goroutines"
}

@test "defined_collection_nil_assignment" {
    run_test "tests/defined_collection_nil_assignment"
}

@test "defined_collection_nil_assignment_goroutines" {
    run_test "tests/defined_collection_nil_assignment_goroutines"
}

@test "defined_collection_types_local_and_elided" {
    run_test "tests/defined_collection_types_local_and_elided"
}

@test "defined_collection_types_local_and_elided_goroutines" {
    run_test "tests/defined_collection_types_local_and_elided_goroutines"
}

@test "defined_collections_assigned_to_underlying_types" {
    run_test "tests/defined_collections_assigned_to_underlying_types"
}

@test "defined_collections_assigned_to_underlying_types_goroutines" {
    run_test "tests/defined_collections_assigned_to_underlying_types_goroutines"
}

@test "defined_float_increments" {
    run_test "tests/defined_float_increments"
}

@test "defined_float_increments_goroutines" {
    run_test "tests/defined_float_increments_goroutines"
}

@test "defined_func_types_of_other_packages_as_interfaces" {
    run_test "tests/defined_func_types_of_other_packages_as_interfaces"
}

@test "defined_integer_arithmetic_in_interfaces" {
    run_test "tests/defined_integer_arithmetic_in_interfaces"
}

@test "defined_map_conversion_lookups" {
    run_test "tests/defined_map_conversion_lookups"
}

@test "defined_map_elements_of_slices" {
    run_test "tests/defined_map_elements_of_slices"
}

@test "defined_map_elements_of_slices_goroutines" {
    run_test "tests/defined_map_elements_of_slices_goroutines"
}

@test "defined_map_missing_entry" {
    run_test "tests/defined_map_missing_entry"
}

@test "defined_map_missing_entry_goroutines" {
    run_test "tests/defined_map_missing_entry_goroutines"
}

@test "defined_map_values_missing_from_maps" {
    run_test "tests/defined_map_values_missing_from_maps"
}

@test "defined_maps_print_everywhere" {
    run_test "tests/defined_maps_print_everywhere"
}

@test "defined_maps_print_everywhere_goroutines" {
    run_test "tests/defined_maps_print_everywhere_goroutines"
}

@test "defined_over_defined_collections" {
    run_test "tests/defined_over_defined_collections"
}

@test "defined_scalar_receivers_read_twice" {
    run_test "tests/defined_scalar_receivers_read_twice"
}

@test "defined_scalar_receivers_read_twice_goroutines" {
    run_test "tests/defined_scalar_receivers_read_twice_goroutines"
}

@test "defined_slice_elements_compared_with_nil" {
    run_test "tests/defined_slice_elements_compared_with_nil"
}

@test "defined_slice_elements_compared_with_nil_goroutines" {
    run_test "tests/defined_slice_elements_compared_with_nil_goroutines"
}

@test "defined_slice_literals_stored_in_elements" {
    run_test "tests/defined_slice_literals_stored_in_elements"
}

@test "defined_slice_literals_stored_in_elements_goroutines" {
    run_test "tests/defined_slice_literals_stored_in_elements_goroutines"
}

@test "defined_slices_of_anonymous_structs_printed" {
    run_test "tests/defined_slices_of_anonymous_structs_printed"
}

@test "defined_slices_of_anonymous_structs_printed_goroutines" {
    run_test "tests/defined_slices_of_anonymous_structs_printed_goroutines"
}

@test "defined_slices_of_maps_printed" {
    run_test "tests/defined_slices_of_maps_printed"
}

@test "defined_slices_of_maps_printed_goroutines" {
    run_test "tests/defined_slices_of_maps_printed_goroutines"
}

@test "defined_slices_print_sort_and_nest" {
    run_test "tests/defined_slices_print_sort_and_nest"
}

@test "defined_slices_print_sort_and_nest_goroutines" {
    run_test "tests/defined_slices_print_sort_and_nest_goroutines"
}

@test "defined_string_conversion_of_fields" {
    run_test "tests/defined_string_conversion_of_fields"
}

@test "defined_string_conversion_of_fields_goroutines" {
    run_test "tests/defined_string_conversion_of_fields_goroutines"
}

@test "defined_string_fields_from_elements" {
    run_test "tests/defined_string_fields_from_elements"
}

@test "defined_string_fields_from_elements_goroutines" {
    run_test "tests/defined_string_fields_from_elements_goroutines"
}

@test "defined_string_types_sliced" {
    run_test "tests/defined_string_types_sliced"
}

@test "defined_string_types_sliced_goroutines" {
    run_test "tests/defined_string_types_sliced_goroutines"
}

@test "defined_strings_and_byte_slices_converted" {
    run_test "tests/defined_strings_and_byte_slices_converted"
}

@test "defined_strings_and_byte_slices_converted_goroutines" {
    run_test "tests/defined_strings_and_byte_slices_converted_goroutines"
}

@test "defined_strings_concatenated" {
    run_test "tests/defined_strings_concatenated"
}

@test "defined_strings_concatenated_goroutines" {
    run_test "tests/defined_strings_concatenated_goroutines"
}

@test "defined_type_method_call_releases_cell" {
    run_test "tests/defined_type_method_call_releases_cell"
}

@test "defined_type_method_call_releases_cell_goroutines" {
    run_test "tests/defined_type_method_call_releases_cell_goroutines"
}

@test "defined_type_of_defined_collection" {
    run_test "tests/defined_type_of_defined_collection"
}

@test "defined_type_of_defined_collection_goroutines" {
    run_test "tests/defined_type_of_defined_collection_goroutines"
}

@test "dependency_defined_array_literals" {
    run_test "tests/dependency_defined_array_literals"
}

@test "dependency_defined_array_literals_goroutines" {
    run_test "tests/dependency_defined_array_literals_goroutines"
}

@test "dependency_local_types_in_interfaces" {
    run_test "tests/dependency_local_types_in_interfaces"
}

@test "dependency_local_types_in_interfaces_goroutines" {
    run_test "tests/dependency_local_types_in_interfaces_goroutines"
}

@test "dependency_named_collection_prints" {
    run_test "tests/dependency_named_collection_prints"
}

@test "dependency_named_collection_prints_goroutines" {
    run_test "tests/dependency_named_collection_prints_goroutines"
}

@test "dependency_types_in_interfaces" {
    run_test "tests/dependency_types_in_interfaces"
}

@test "dependency_types_in_interfaces_goroutines" {
    run_test "tests/dependency_types_in_interfaces_goroutines"
}

@test "deref_assign_through_selector" {
    run_test "tests/deref_assign_through_selector"
}

@test "deref_assign_through_selector_goroutines" {
    run_test "tests/deref_assign_through_selector_goroutines"
}

@test "deref_value_copies" {
    run_test "tests/deref_value_copies"
}

@test "deref_value_copies_goroutines" {
    run_test "tests/deref_value_copies_goroutines"
}

@test "dereferenced_elements_stored_in_interfaces" {
    run_test "tests/dereferenced_elements_stored_in_interfaces"
}

@test "dereferenced_elements_stored_in_interfaces_goroutines" {
    run_test "tests/dereferenced_elements_stored_in_interfaces_goroutines"
}

@test "dereferenced_pointer_receiver_arg_order" {
    run_test "tests/dereferenced_pointer_receiver_arg_order"
}

@test "dereferenced_pointer_receiver_arg_order_goroutines" {
    run_test "tests/dereferenced_pointer_receiver_arg_order_goroutines"
}

@test "dereferenced_pointers_boxed_into_interfaces" {
    run_test "tests/dereferenced_pointers_boxed_into_interfaces"
}

@test "dereferenced_pointers_boxed_into_interfaces_goroutines" {
    run_test "tests/dereferenced_pointers_boxed_into_interfaces_goroutines"
}

@test "disjoint_pointer_projections" {
    run_test "tests/disjoint_pointer_projections"
}

@test "dividing_by_constants" {
    run_test "tests/dividing_by_constants"
}

@test "dynamic_format_strings" {
    run_test "tests/dynamic_format_strings"
}

@test "elem_ptr_call_args" {
    run_test "tests/elem_ptr_call_args"
}

@test "elem_ptr_call_args_goroutines" {
    run_test "tests/elem_ptr_call_args_goroutines"
}

@test "element_method_argument_reads_the_element" {
    run_test "tests/element_method_argument_reads_the_element"
}

@test "element_pointers_print" {
    run_test "tests/element_pointers_print"
}

@test "element_pointers_print_goroutines" {
    run_test "tests/element_pointers_print_goroutines"
}

@test "elided_elements_of_named_pointer_types" {
    run_test "tests/elided_elements_of_named_pointer_types"
}

@test "elided_nested_composites" {
    run_test "tests/elided_nested_composites"
}

@test "else_if_init" {
    run_test "tests/else_if_init"
}

@test "embedded_error_return" {
    run_test "tests/embedded_error_return"
}

@test "embedded_external_method_promotion" {
    run_test "tests/embedded_external_method_promotion"
}

@test "embedded_interface_promoted_methods" {
    run_test "tests/embedded_interface_promoted_methods"
}

@test "embedded_interface_promoted_methods_goroutines" {
    run_test "tests/embedded_interface_promoted_methods_goroutines"
}

@test "embedded_io_writer_forwards_write" {
    run_test "tests/embedded_io_writer_forwards_write"
}

@test "embedded_method_promotion" {
    run_test "tests/embedded_method_promotion"
}

@test "embedded_pointer_cycles" {
    run_test "tests/embedded_pointer_cycles"
}

@test "embedded_pointer_cycles_goroutines" {
    run_test "tests/embedded_pointer_cycles_goroutines"
}

@test "embedded_rwmutex" {
    run_test "tests/embedded_rwmutex"
}

@test "embedded_rwmutex_goroutines" {
    run_test "tests/embedded_rwmutex_goroutines"
}

@test "embedded_structs" {
    run_test "tests/embedded_structs"
}

@test "empty_interface_value_copy" {
    run_test "tests/empty_interface_value_copy"
}

@test "empty_interface_value_copy_goroutines" {
    run_test "tests/empty_interface_value_copy_goroutines"
}

@test "encoding_csv_records" {
    run_test "tests/encoding_csv_records"
}

@test "encoding_hex_dump_and_errors" {
    run_test "tests/encoding_hex_dump_and_errors"
}

@test "enums_iota" {
    run_test "tests/enums_iota"
}

@test "error_any_many_candidates" {
    run_test "tests/error_any_many_candidates"
}

@test "error_argument_clone" {
    run_test "tests/error_argument_clone"
}

@test "error_assertion_assigned_in_recover" {
    run_test "tests/error_assertion_assigned_in_recover"
}

@test "error_assertion_concrete" {
    run_test "tests/error_assertion_concrete"
}

@test "error_assertion_concrete_goroutines" {
    run_test "tests/error_assertion_concrete_goroutines"
}

@test "error_channel_values" {
    run_test "tests/error_channel_values"
}

@test "error_channel_values_goroutines" {
    run_test "tests/error_channel_values_goroutines"
}

@test "error_conversions_and_error_vars" {
    run_test "tests/error_conversions_and_error_vars"
}

@test "error_conversions_and_error_vars_goroutines" {
    run_test "tests/error_conversions_and_error_vars_goroutines"
}

@test "error_copy_and_identity" {
    run_test "tests/error_copy_and_identity"
}

@test "error_copy_and_identity_goroutines" {
    run_test "tests/error_copy_and_identity_goroutines"
}

@test "error_custom_type_in_interface" {
    run_test "tests/error_custom_type_in_interface"
}

@test "error_custom_type_in_interface_goroutines" {
    run_test "tests/error_custom_type_in_interface_goroutines"
}

@test "error_dynamic_type_name" {
    run_test "tests/error_dynamic_type_name"
}

@test "error_dynamic_type_name_goroutines" {
    run_test "tests/error_dynamic_type_name_goroutines"
}

@test "error_equivalent_interface" {
    run_test "tests/error_equivalent_interface"
}

@test "error_equivalent_interface_goroutines" {
    run_test "tests/error_equivalent_interface_goroutines"
}

@test "error_field_return" {
    run_test "tests/error_field_return"
}

@test "error_handling" {
    run_test "tests/error_handling"
}

@test "error_in_interface_value" {
    run_test "tests/error_in_interface_value"
}

@test "error_in_interface_value_goroutines" {
    run_test "tests/error_in_interface_value_goroutines"
}

@test "error_map_values" {
    run_test "tests/error_map_values"
}

@test "error_method_collections_printed" {
    run_test "tests/error_method_collections_printed"
}

@test "error_method_collections_printed_goroutines" {
    run_test "tests/error_method_collections_printed_goroutines"
}

@test "error_method_on_error_field" {
    run_test "tests/error_method_on_error_field"
}

@test "error_method_on_error_interface" {
    run_test "tests/error_method_on_error_interface"
}

@test "error_named_string_assignment" {
    run_test "tests/error_named_string_assignment"
}

@test "error_sentinel_comparison" {
    run_test "tests/error_sentinel_comparison"
}

@test "error_simple" {
    run_test "tests/error_simple"
}

@test "error_slice_range" {
    run_test "tests/error_slice_range"
}

@test "error_slice_tuple_assignment" {
    run_test "tests/error_slice_tuple_assignment"
}

@test "error_slices_print" {
    run_test "tests/error_slices_print"
}

@test "error_slices_print_goroutines" {
    run_test "tests/error_slices_print_goroutines"
}

@test "error_taken_out_of_interface_is_a_copy" {
    run_test "tests/error_taken_out_of_interface_is_a_copy"
}

@test "error_taken_out_of_interface_is_a_copy_goroutines" {
    run_test "tests/error_taken_out_of_interface_is_a_copy_goroutines"
}

@test "error_type_names_of_imported_packages" {
    run_test "tests/error_type_names_of_imported_packages"
}

@test "error_type_names_of_imported_packages_goroutines" {
    run_test "tests/error_type_names_of_imported_packages_goroutines"
}

@test "error_values_compared_by_value" {
    run_test "tests/error_values_compared_by_value"
}

@test "error_values_compared_by_value_dependency" {
    run_test "tests/error_values_compared_by_value_dependency"
}

@test "error_values_compared_by_value_goroutines" {
    run_test "tests/error_values_compared_by_value_goroutines"
}

@test "errorf_arguments_read_one_struct" {
    run_test "tests/errorf_arguments_read_one_struct"
}

@test "errorf_arguments_read_one_struct_goroutines" {
    run_test "tests/errorf_arguments_read_one_struct_goroutines"
}

@test "errors_as_interface_target" {
    run_test "tests/errors_as_interface_target"
}

@test "errors_as_interface_target_goroutines" {
    run_test "tests/errors_as_interface_target_goroutines"
}

@test "errors_as_local_interface_targets" {
    run_test "tests/errors_as_local_interface_targets"
}

@test "errors_as_pointer_errors_from_interface_values" {
    run_test "tests/errors_as_pointer_errors_from_interface_values"
}

@test "errors_as_pointer_errors_from_interface_values_goroutines" {
    run_test "tests/errors_as_pointer_errors_from_interface_values_goroutines"
}

@test "errors_chain_across_packages" {
    run_test "tests/errors_chain_across_packages"
}

@test "errors_chain_across_packages_goroutines" {
    run_test "tests/errors_chain_across_packages_goroutines"
}

@test "errors_custom" {
    run_test "tests/errors_custom"
}

@test "errors_is_calls_is_methods" {
    run_test "tests/errors_is_calls_is_methods"
}

@test "errors_is_calls_is_methods_goroutines" {
    run_test "tests/errors_is_calls_is_methods_goroutines"
}

@test "errors_new_string_from_byte_field" {
    run_test "tests/errors_new_string_from_byte_field"
}

@test "errors_received_from_channels" {
    run_test "tests/errors_received_from_channels"
}

@test "errors_received_from_channels_goroutines" {
    run_test "tests/errors_received_from_channels_goroutines"
}

@test "errors_unsupported_is_a_sentinel" {
    run_test "tests/errors_unsupported_is_a_sentinel"
}

@test "errors_unsupported_sentinel" {
    run_test "tests/errors_unsupported_sentinel"
}

@test "errors_wrap_is_as_unwrap" {
    run_test "tests/errors_wrap_is_as_unwrap"
}

@test "errors_wrap_is_as_unwrap_goroutines" {
    run_test "tests/errors_wrap_is_as_unwrap_goroutines"
}

@test "errors_wrapped_in_another_package" {
    run_test "tests/errors_wrapped_in_another_package"
}

@test "errors_wrapped_through_pointer" {
    run_test "tests/errors_wrapped_through_pointer"
}

@test "errors_wrapped_through_pointer_goroutines" {
    run_test "tests/errors_wrapped_through_pointer_goroutines"
}

@test "evaluation_order_of_element_writes" {
    run_test "tests/evaluation_order_of_element_writes"
}

@test "evaluation_order_of_element_writes_goroutines" {
    run_test "tests/evaluation_order_of_element_writes_goroutines"
}

@test "everyday_shapes_animals_errors" {
    run_test "tests/everyday_shapes_animals_errors"
}

@test "exec_command_args_stub" {
    run_test "tests/exec_command_args_stub"
}

@test "exec_command_io_fields" {
    run_test "tests/exec_command_io_fields"
}

@test "exec_command_output_stub" {
    run_test "tests/exec_command_output_stub"
}

@test "exec_exit_error_assertion" {
    run_test "tests/exec_exit_error_assertion"
}

@test "exec_go_list_pipes" {
    run_test "tests/exec_go_list_pipes"
}

@test "exec_look_path_not_found" {
    run_test "tests/exec_look_path_not_found"
}

@test "exec_look_path_success" {
    run_test "tests/exec_look_path_success"
}

@test "exec_look_path_success_goroutines" {
    run_test "tests/exec_look_path_success_goroutines"
}

@test "expanded_results_into_any_parameters" {
    run_test "tests/expanded_results_into_any_parameters"
}

@test "expression_parser" {
    run_test "tests/expression_parser"
}

@test "expression_parser_goroutines" {
    run_test "tests/expression_parser_goroutines"
}

@test "external_atomic_int32_add" {
    run_test "tests/external_atomic_int32_add"
}

@test "external_named_integer_conversion" {
    run_test "tests/external_named_integer_conversion"
}

@test "external_package_global_init" {
    run_test "tests/external_package_global_init"
}

@test "external_packages" {
    run_test "tests/external_packages"
}

@test "external_simple" {
    run_test "tests/external_simple"
}

@test "external_stdlib_variadic" {
    run_test "tests/external_stdlib_variadic"
}

@test "external_stub_closure_capture" {
    run_test "tests/external_stub_closure_capture"
}

@test "external_stub_selector_args" {
    run_test "tests/external_stub_selector_args"
}

@test "fallthrough_switch" {
    run_test "tests/fallthrough_switch"
}

@test "field_addresses_passed_together_goroutines" {
    run_test "tests/field_addresses_passed_together_goroutines"
}

@test "field_writes_through_element_pointer_results" {
    run_test "tests/field_writes_through_element_pointer_results"
}

@test "field_writes_through_element_pointer_results_goroutines" {
    run_test "tests/field_writes_through_element_pointer_results_goroutines"
}

@test "file_io" {
    run_test "tests/file_io"
}

@test "filemode_constant_scope" {
    run_test "tests/filemode_constant_scope"
}

@test "filemode_implicit_string" {
    run_test "tests/filemode_implicit_string"
}

@test "filemode_interface_dispatch" {
    run_test "tests/filemode_interface_dispatch"
}

@test "filemode_isregular" {
    run_test "tests/filemode_isregular"
}

@test "filemode_isregular_goroutines" {
    run_test "tests/filemode_isregular_goroutines"
}

@test "filemode_method_values" {
    run_test "tests/filemode_method_values"
}

@test "filemode_perm" {
    run_test "tests/filemode_perm"
}

@test "filemode_perm_goroutines" {
    run_test "tests/filemode_perm_goroutines"
}

@test "filemode_string" {
    run_test "tests/filemode_string"
}

@test "filemode_string_goroutines" {
    run_test "tests/filemode_string_goroutines"
}

@test "filemode_type" {
    run_test "tests/filemode_type"
}

@test "filemode_type_goroutines" {
    run_test "tests/filemode_type_goroutines"
}

@test "filemode_type_imported" {
    run_test "tests/filemode_type_imported"
}

@test "filemode_with_filepath" {
    run_test "tests/filemode_with_filepath"
}

@test "filemode_with_getenv" {
    run_test "tests/filemode_with_getenv"
}

@test "flag_parsing" {
    run_test "tests/flag_parsing"
}

@test "flag_set_parse_writes_targets" {
    run_test "tests/flag_set_parse_writes_targets"
}

@test "flag_writer_output" {
    run_test "tests/flag_writer_output"
}

@test "flate_levels_match_go" {
    run_test "tests/flate_levels_match_go"
}

@test "float_constant_expressions_fold" {
    run_test "tests/float_constant_expressions_fold"
}

@test "float_context_int_constants" {
    run_test "tests/float_context_int_constants"
}

@test "float_default_format" {
    run_test "tests/float_default_format"
}

@test "float_default_format_goroutines" {
    run_test "tests/float_default_format_goroutines"
}

@test "float_literal_forms" {
    run_test "tests/float_literal_forms"
}

@test "float_literal_forms_goroutines" {
    run_test "tests/float_literal_forms_goroutines"
}

@test "float_map_keys" {
    run_test "tests/float_map_keys"
}

@test "float_map_keys_in_practice" {
    run_test "tests/float_map_keys_in_practice"
}

@test "float_map_keys_in_practice_goroutines" {
    run_test "tests/float_map_keys_in_practice_goroutines"
}

@test "float_struct_map_keys" {
    run_test "tests/float_struct_map_keys"
}

@test "float_struct_map_keys_goroutines" {
    run_test "tests/float_struct_map_keys_goroutines"
}

@test "fmt_append_functions" {
    run_test "tests/fmt_append_functions"
}

@test "fmt_append_functions_goroutines" {
    run_test "tests/fmt_append_functions_goroutines"
}

@test "fmt_errorf_interface_field" {
    run_test "tests/fmt_errorf_interface_field"
}

@test "fmt_errorf_type_name" {
    run_test "tests/fmt_errorf_type_name"
}

@test "fmt_pointer_slice_stringer" {
    run_test "tests/fmt_pointer_slice_stringer"
}

@test "fmt_print_results_assigned" {
    run_test "tests/fmt_print_results_assigned"
}

@test "fmt_print_results_used" {
    run_test "tests/fmt_print_results_used"
}

@test "fmt_println" {
    run_test "tests/fmt_println"
}

@test "fmt_println_repeated_selector_concurrent" {
    run_test "tests/fmt_println_repeated_selector_concurrent"
}

@test "fmt_scan_edge_cases" {
    run_test "tests/fmt_scan_edge_cases"
}

@test "fmt_scan_stdin" {
    run_test "tests/fmt_scan_stdin"
}

@test "fmt_scan_strings_and_readers" {
    run_test "tests/fmt_scan_strings_and_readers"
}

@test "fmt_sprint_and_sprintln" {
    run_test "tests/fmt_sprint_and_sprintln"
}

@test "fmt_sprint_and_sprintln_goroutines" {
    run_test "tests/fmt_sprint_and_sprintln_goroutines"
}

@test "fmt_sprintf_type_name_call" {
    run_test "tests/fmt_sprintf_type_name_call"
}

@test "fmt_sscan_operands" {
    run_test "tests/fmt_sscan_operands"
}

@test "fmt_stringer_any_round_trip" {
    run_test "tests/fmt_stringer_any_round_trip"
}

@test "fmt_stringer_any_round_trip_goroutines" {
    run_test "tests/fmt_stringer_any_round_trip_goroutines"
}

@test "fmt_stringer_imported_types" {
    run_test "tests/fmt_stringer_imported_types"
}

@test "fmt_stringer_imported_types_goroutines" {
    run_test "tests/fmt_stringer_imported_types_goroutines"
}

@test "fmt_stringer_values" {
    run_test "tests/fmt_stringer_values"
}

@test "fmt_stringer_values_goroutines" {
    run_test "tests/fmt_stringer_values_goroutines"
}

@test "fmt_stringer_widths" {
    run_test "tests/fmt_stringer_widths"
}

@test "fmt_stringer_widths_goroutines" {
    run_test "tests/fmt_stringer_widths_goroutines"
}

@test "fmt_verbs_that_do_not_fit_the_argument" {
    run_test "tests/fmt_verbs_that_do_not_fit_the_argument"
}

@test "for_loops" {
    run_test "tests/for_loops"
}

@test "forty_thousand_armed_timers" {
    run_test "tests/forty_thousand_armed_timers"
}

@test "fprintf_printer_writer_pattern" {
    run_test "tests/fprintf_printer_writer_pattern"
}

@test "fprintf_to_buffer" {
    run_test "tests/fprintf_to_buffer"
}

@test "fprintf_to_io_writer" {
    run_test "tests/fprintf_to_io_writer"
}

@test "fprintf_to_writers_with_mutexes" {
    run_test "tests/fprintf_to_writers_with_mutexes"
}

@test "fprintf_user_defined_writer" {
    run_test "tests/fprintf_user_defined_writer"
}

@test "fprintln_writers" {
    run_test "tests/fprintln_writers"
}

@test "fprintln_writers_plain" {
    run_test "tests/fprintln_writers_plain"
}

@test "full_slice_expressions" {
    run_test "tests/full_slice_expressions"
}

@test "full_slice_of_defined_slice" {
    run_test "tests/full_slice_of_defined_slice"
}

@test "full_slice_of_defined_slice_goroutines" {
    run_test "tests/full_slice_of_defined_slice_goroutines"
}

@test "func_field_call_literal_args" {
    run_test "tests/func_field_call_literal_args"
}

@test "func_literal_keyword_params" {
    run_test "tests/func_literal_keyword_params"
}

@test "func_range_variables_reassigned" {
    run_test "tests/func_range_variables_reassigned"
}

@test "func_range_variables_reassigned_goroutines" {
    run_test "tests/func_range_variables_reassigned_goroutines"
}

@test "func_type_alias_implements_interface" {
    run_test "tests/func_type_alias_implements_interface"
}

@test "func_type_method_values" {
    run_test "tests/func_type_method_values"
}

@test "func_type_method_values_goroutines" {
    run_test "tests/func_type_method_values_goroutines"
}

@test "func_types_taking_imported_interfaces" {
    run_test "tests/func_types_taking_imported_interfaces"
}

@test "func_types_taking_imported_interfaces_goroutines" {
    run_test "tests/func_types_taking_imported_interfaces_goroutines"
}

@test "func_value_argument_reassigned_by_callee" {
    run_test "tests/func_value_argument_reassigned_by_callee"
}

@test "func_value_call_results_print" {
    run_test "tests/func_value_call_results_print"
}

@test "func_value_call_results_print_goroutines" {
    run_test "tests/func_value_call_results_print_goroutines"
}

@test "func_value_channels" {
    run_test "tests/func_value_channels"
}

@test "func_value_channels_goroutines" {
    run_test "tests/func_value_channels_goroutines"
}

@test "func_values_are_copied" {
    run_test "tests/func_values_are_copied"
}

@test "func_values_are_copied_goroutines" {
    run_test "tests/func_values_are_copied_goroutines"
}

@test "func_values_stored_in_elements" {
    run_test "tests/func_values_stored_in_elements"
}

@test "func_values_stored_in_elements_goroutines" {
    run_test "tests/func_values_stored_in_elements_goroutines"
}

@test "func_vars_declared_from_slice_elements" {
    run_test "tests/func_vars_declared_from_slice_elements"
}

@test "function_field_calls" {
    run_test "tests/function_field_calls"
}

@test "function_literal_named_result" {
    run_test "tests/function_literal_named_result"
}

@test "function_literals_closures" {
    run_test "tests/function_literals_closures"
}

@test "function_local_collection_types_in_interfaces" {
    run_test "tests/function_local_collection_types_in_interfaces"
}

@test "function_local_collection_types_in_interfaces_goroutines" {
    run_test "tests/function_local_collection_types_in_interfaces_goroutines"
}

@test "function_local_interface_impls" {
    run_test "tests/function_local_interface_impls"
}

@test "function_local_interface_impls_goroutines" {
    run_test "tests/function_local_interface_impls_goroutines"
}

@test "function_map_literal" {
    run_test "tests/function_map_literal"
}

@test "function_receiver_returned_as_interface" {
    run_test "tests/function_receiver_returned_as_interface"
}

@test "function_return_assignment" {
    run_test "tests/function_return_assignment"
}

@test "function_type_alias_struct_field" {
    run_test "tests/function_type_alias_struct_field"
}

@test "function_type_assertion_call" {
    run_test "tests/function_type_assertion_call"
}

@test "function_type_methods_chained" {
    run_test "tests/function_type_methods_chained"
}

@test "function_type_methods_chained_goroutines" {
    run_test "tests/function_type_methods_chained_goroutines"
}

@test "function_type_pointer_return" {
    run_test "tests/function_type_pointer_return"
}

@test "function_type_value_receiver_is_a_copy" {
    run_test "tests/function_type_value_receiver_is_a_copy"
}

@test "function_type_value_receiver_is_a_copy_goroutines" {
    run_test "tests/function_type_value_receiver_is_a_copy_goroutines"
}

@test "function_types" {
    run_test "tests/function_types"
}

@test "function_value_call_edges" {
    run_test "tests/function_value_call_edges"
}

@test "function_value_parameter_method_argument" {
    run_test "tests/function_value_parameter_method_argument"
}

@test "function_value_taken_out_of_interface" {
    run_test "tests/function_value_taken_out_of_interface"
}

@test "function_value_taken_out_of_interface_goroutines" {
    run_test "tests/function_value_taken_out_of_interface_goroutines"
}

@test "functions_and_method_values_in_interfaces" {
    run_test "tests/functions_and_method_values_in_interfaces"
}

@test "functions_and_method_values_in_interfaces_goroutines" {
    run_test "tests/functions_and_method_values_in_interfaces_goroutines"
}

@test "functions_multiple_return" {
    run_test "tests/functions_multiple_return"
}

@test "functions_that_end_without_a_return" {
    run_test "tests/functions_that_end_without_a_return"
}

@test "generic_any_method_value_copy" {
    run_test "tests/generic_any_method_value_copy"
}

@test "generic_array_type_param_elements" {
    run_test "tests/generic_array_type_param_elements"
}

@test "generic_byte_sequence_package" {
    run_test "tests/generic_byte_sequence_package"
}

@test "generic_byte_sequence_package_goroutines" {
    run_test "tests/generic_byte_sequence_package_goroutines"
}

@test "generic_byte_sequence_slice" {
    run_test "tests/generic_byte_sequence_slice"
}

@test "generic_byte_sequence_slice_alias" {
    run_test "tests/generic_byte_sequence_slice_alias"
}

@test "generic_cache_and_grouping" {
    run_test "tests/generic_cache_and_grouping"
}

@test "generic_cache_and_grouping_goroutines" {
    run_test "tests/generic_cache_and_grouping_goroutines"
}

@test "generic_call_results_print" {
    run_test "tests/generic_call_results_print"
}

@test "generic_call_results_print_goroutines" {
    run_test "tests/generic_call_results_print_goroutines"
}

@test "generic_collections_package" {
    run_test "tests/generic_collections_package"
}

@test "generic_collections_package_goroutines" {
    run_test "tests/generic_collections_package_goroutines"
}

@test "generic_comparable_pointer_identity" {
    run_test "tests/generic_comparable_pointer_identity"
}

@test "generic_dependency_channels_and_constrained_fields" {
    run_test "tests/generic_dependency_channels_and_constrained_fields"
}

@test "generic_dependency_channels_and_constrained_fields_goroutines" {
    run_test "tests/generic_dependency_channels_and_constrained_fields_goroutines"
}

@test "generic_function_type_alias" {
    run_test "tests/generic_function_type_alias"
}

@test "generic_functions_of_another_package" {
    run_test "tests/generic_functions_of_another_package"
}

@test "generic_helpers_and_sets" {
    run_test "tests/generic_helpers_and_sets"
}

@test "generic_helpers_and_sets_goroutines" {
    run_test "tests/generic_helpers_and_sets_goroutines"
}

@test "generic_interface_instances_need_their_method_types" {
    run_test "tests/generic_interface_instances_need_their_method_types"
}

@test "generic_interface_method_calls" {
    run_test "tests/generic_interface_method_calls"
}

@test "generic_list_tree_optional" {
    run_test "tests/generic_list_tree_optional"
}

@test "generic_list_tree_optional_goroutines" {
    run_test "tests/generic_list_tree_optional_goroutines"
}

@test "generic_mutating_type_param_slice" {
    run_test "tests/generic_mutating_type_param_slice"
}

@test "generic_parallel_map" {
    run_test "tests/generic_parallel_map"
}

@test "generic_pointer_interface_type_arg" {
    run_test "tests/generic_pointer_interface_type_arg"
}

@test "generic_receivers_and_phantom_types" {
    run_test "tests/generic_receivers_and_phantom_types"
}

@test "generic_struct_local_copy" {
    run_test "tests/generic_struct_local_copy"
}

@test "generic_struct_local_copy_goroutines" {
    run_test "tests/generic_struct_local_copy_goroutines"
}

@test "generic_struct_pointer_receiver" {
    run_test "tests/generic_struct_pointer_receiver"
}

@test "generic_struct_pointer_receiver_goroutines" {
    run_test "tests/generic_struct_pointer_receiver_goroutines"
}

@test "generic_sums_of_defined_floats" {
    run_test "tests/generic_sums_of_defined_floats"
}

@test "generic_sums_of_defined_floats_goroutines" {
    run_test "tests/generic_sums_of_defined_floats_goroutines"
}

@test "generic_type_param_method_call" {
    run_test "tests/generic_type_param_method_call"
}

@test "generic_type_switch_cases_of_type_arguments" {
    run_test "tests/generic_type_switch_cases_of_type_arguments"
}

@test "generic_type_switch_cases_of_type_arguments_goroutines" {
    run_test "tests/generic_type_switch_cases_of_type_arguments_goroutines"
}

@test "generic_types_embedded_in_structs" {
    run_test "tests/generic_types_embedded_in_structs"
}

@test "generic_types_embedded_in_structs_goroutines" {
    run_test "tests/generic_types_embedded_in_structs_goroutines"
}

@test "generic_types_from_another_package" {
    run_test "tests/generic_types_from_another_package"
}

@test "generic_types_from_another_package_goroutines" {
    run_test "tests/generic_types_from_another_package_goroutines"
}

@test "generics_basic" {
    run_test "tests/generics_basic"
}

@test "getter_returns_copy" {
    run_test "tests/getter_returns_copy"
}

@test "getter_returns_copy_goroutines" {
    run_test "tests/getter_returns_copy_goroutines"
}

@test "global_fixed_array" {
    run_test "tests/global_fixed_array"
}

@test "global_inferred_array" {
    run_test "tests/global_inferred_array"
}

@test "global_pointer_argument_lock_lifetime" {
    run_test "tests/global_pointer_argument_lock_lifetime"
}

@test "global_pointer_method_reaches_global" {
    run_test "tests/global_pointer_method_reaches_global"
}

@test "global_pointer_method_reaches_global_goroutines" {
    run_test "tests/global_pointer_method_reaches_global_goroutines"
}

@test "go_method_call_with_closure_argument" {
    run_test "tests/go_method_call_with_closure_argument"
}

@test "go_names_drop" {
    run_test "tests/go_names_drop"
}

@test "go_statement_any_capture" {
    run_test "tests/go_statement_any_capture"
}

@test "go_statement_copies_slice_header" {
    run_test "tests/go_statement_copies_slice_header"
}

@test "go_value_method_copies_its_receiver" {
    run_test "tests/go_value_method_copies_its_receiver"
}

@test "goroutine_capture_rust_keyword" {
    run_test "tests/goroutine_capture_rust_keyword"
}

@test "goroutine_captures_any_range_values" {
    run_test "tests/goroutine_captures_any_range_values"
}

@test "goroutine_defer_unlock_in_loop" {
    run_test "tests/goroutine_defer_unlock_in_loop"
}

@test "goroutine_function_param_capture" {
    run_test "tests/goroutine_function_param_capture"
}

@test "goroutine_literal_channel_parameters" {
    run_test "tests/goroutine_literal_channel_parameters"
}

@test "goroutine_panic_recover" {
    run_test "tests/goroutine_panic_recover"
}

@test "goroutine_panic_runs_deferred_calls" {
    run_test "tests/goroutine_panic_runs_deferred_calls"
}

@test "goroutine_parameters_set_to_nil" {
    run_test "tests/goroutine_parameters_set_to_nil"
}

@test "goroutine_parameters_set_to_nil_goroutines" {
    run_test "tests/goroutine_parameters_set_to_nil_goroutines"
}

@test "goroutine_pointer_capture_alias" {
    run_test "tests/goroutine_pointer_capture_alias"
}

@test "goroutine_range_channel_argument" {
    run_test "tests/goroutine_range_channel_argument"
}

@test "goroutines_basic" {
    run_test "tests/goroutines_basic"
}

@test "goroutines_pass_range_values_to_another_package" {
    run_test "tests/goroutines_pass_range_values_to_another_package"
}

@test "goroutines_ready_at_once_all_run" {
    run_test "tests/goroutines_ready_at_once_all_run"
}

@test "goroutines_run_beside_one_allocating_in_a_loop" {
    run_test "tests/goroutines_run_beside_one_allocating_in_a_loop"
}

@test "goroutines_run_beside_one_collecting_in_a_loop" {
    run_test "tests/goroutines_run_beside_one_collecting_in_a_loop"
}

@test "goroutines_run_while_another_collects" {
    run_test "tests/goroutines_run_while_another_collects"
}

@test "goroutines_share_captured_variables" {
    run_test "tests/goroutines_share_captured_variables"
}

@test "goroutines_simple" {
    run_test "tests/goroutines_simple"
}

@test "goto_inside_range_loops" {
    run_test "tests/goto_inside_range_loops"
}

@test "goto_interleaved_labels" {
    run_test "tests/goto_interleaved_labels"
}

@test "goto_interleaved_labels_goroutines" {
    run_test "tests/goto_interleaved_labels_goroutines"
}

@test "goto_label_scopes" {
    run_test "tests/goto_label_scopes"
}

@test "goto_label_scopes_goroutines" {
    run_test "tests/goto_label_scopes_goroutines"
}

@test "goto_labels" {
    run_test "tests/goto_labels"
}

@test "grid_rows" {
    run_test "tests/grid_rows"
}

@test "grid_rows_goroutines" {
    run_test "tests/grid_rows_goroutines"
}

@test "gzip_round_trips_from_source" {
    run_test "tests/gzip_round_trips_from_source"
}

@test "gzip_round_trips_from_source_goroutines" {
    run_test "tests/gzip_round_trips_from_source_goroutines"
}

@test "hash_crc32_adler32" {
    run_test "tests/hash_crc32_adler32"
}

@test "hash_fnv_and_utf16_from_source" {
    run_test "tests/hash_fnv_and_utf16_from_source"
}

@test "hello_world" {
    run_test "tests/hello_world"
}

@test "helper_binding_global_names" {
    run_test "tests/helper_binding_global_names"
}

@test "helper_binding_global_names_goroutines" {
    run_test "tests/helper_binding_global_names_goroutines"
}

@test "html_escaping_from_source" {
    run_test "tests/html_escaping_from_source"
}

@test "html_escaping_from_source_goroutines" {
    run_test "tests/html_escaping_from_source_goroutines"
}

@test "if_else_basic" {
    run_test "tests/if_else_basic"
}

@test "import_aliases" {
    run_test "tests/import_aliases"
}

@test "imported_embedded_method_promotion" {
    run_test "tests/imported_embedded_method_promotion"
}

@test "imported_interfaces_embedding_two_asserted" {
    run_test "tests/imported_interfaces_embedding_two_asserted"
}

@test "imported_interfaces_embedding_two_asserted_goroutines" {
    run_test "tests/imported_interfaces_embedding_two_asserted_goroutines"
}

@test "imported_pointer_global_nil" {
    run_test "tests/imported_pointer_global_nil"
}

@test "imported_pointer_global_nil_goroutines" {
    run_test "tests/imported_pointer_global_nil_goroutines"
}

@test "index_unions_of_slices_and_arrays" {
    run_test "tests/index_unions_of_slices_and_arrays"
}

@test "index_with_integer_type_parameter" {
    run_test "tests/index_with_integer_type_parameter"
}

@test "infinite_loop_tuple_return" {
    run_test "tests/infinite_loop_tuple_return"
}

@test "init_functions" {
    run_test "tests/init_functions"
}

@test "init_order_complex" {
    run_test "tests/init_order_complex"
}

@test "int_is_64_bit" {
    run_test "tests/int_is_64_bit"
}

@test "int_is_64_bit_goroutines" {
    run_test "tests/int_is_64_bit_goroutines"
}

@test "integer_overflow_wraps" {
    run_test "tests/integer_overflow_wraps"
}

@test "integer_overflow_wraps_goroutines" {
    run_test "tests/integer_overflow_wraps_goroutines"
}

@test "interface_arg_wrapped_struct_field" {
    run_test "tests/interface_arg_wrapped_struct_field"
}

@test "interface_asserted_collection_consumers" {
    run_test "tests/interface_asserted_collection_consumers"
}

@test "interface_asserted_collection_consumers_goroutines" {
    run_test "tests/interface_asserted_collection_consumers_goroutines"
}

@test "interface_assertion_from_range_variable" {
    run_test "tests/interface_assertion_from_range_variable"
}

@test "interface_assertion_from_range_variable_goroutines" {
    run_test "tests/interface_assertion_from_range_variable_goroutines"
}

@test "interface_assertion_skips_builtin_stub_types" {
    run_test "tests/interface_assertion_skips_builtin_stub_types"
}

@test "interface_assertion_skips_builtin_stub_types_goroutines" {
    run_test "tests/interface_assertion_skips_builtin_stub_types_goroutines"
}

@test "interface_basic" {
    run_test "tests/interface_basic"
}

@test "interface_collections_print_pointer_stringers" {
    run_test "tests/interface_collections_print_pointer_stringers"
}

@test "interface_collections_print_pointer_stringers_goroutines" {
    run_test "tests/interface_collections_print_pointer_stringers_goroutines"
}

@test "interface_compare_adapted_and_redeclared" {
    run_test "tests/interface_compare_adapted_and_redeclared"
}

@test "interface_compare_adapted_and_redeclared_goroutines" {
    run_test "tests/interface_compare_adapted_and_redeclared_goroutines"
}

@test "interface_compare_with_embedded_interface" {
    run_test "tests/interface_compare_with_embedded_interface"
}

@test "interface_compare_with_embedded_interface_goroutines" {
    run_test "tests/interface_compare_with_embedded_interface_goroutines"
}

@test "interface_compares_with_itself_goroutines" {
    run_test "tests/interface_compares_with_itself_goroutines"
}

@test "interface_conversions_of_constants" {
    run_test "tests/interface_conversions_of_constants"
}

@test "interface_conversions_of_constants_goroutines" {
    run_test "tests/interface_conversions_of_constants_goroutines"
}

@test "interface_elements_called_recursively" {
    run_test "tests/interface_elements_called_recursively"
}

@test "interface_elements_called_recursively_goroutines" {
    run_test "tests/interface_elements_called_recursively_goroutines"
}

@test "interface_embed_upcast" {
    run_test "tests/interface_embed_upcast"
}

@test "interface_embedded_method" {
    run_test "tests/interface_embedded_method"
}

@test "interface_embedding_two_interfaces" {
    run_test "tests/interface_embedding_two_interfaces"
}

@test "interface_embedding_two_interfaces_goroutines" {
    run_test "tests/interface_embedding_two_interfaces_goroutines"
}

@test "interface_embeds_fmt_stringer" {
    run_test "tests/interface_embeds_fmt_stringer"
}

@test "interface_field_method_reentry" {
    run_test "tests/interface_field_method_reentry"
}

@test "interface_field_method_reentry_goroutines" {
    run_test "tests/interface_field_method_reentry_goroutines"
}

@test "interface_field_selector_assign" {
    run_test "tests/interface_field_selector_assign"
}

@test "interface_function_assertion_binding" {
    run_test "tests/interface_function_assertion_binding"
}

@test "interface_function_assertion_binding_goroutines" {
    run_test "tests/interface_function_assertion_binding_goroutines"
}

@test "interface_literal_element_releases_variable" {
    run_test "tests/interface_literal_element_releases_variable"
}

@test "interface_literal_element_releases_variable_goroutines" {
    run_test "tests/interface_literal_element_releases_variable_goroutines"
}

@test "interface_map_keys_with_stringers" {
    run_test "tests/interface_map_keys_with_stringers"
}

@test "interface_map_keys_with_stringers_goroutines" {
    run_test "tests/interface_map_keys_with_stringers_goroutines"
}

@test "interface_map_literal_assignment" {
    run_test "tests/interface_map_literal_assignment"
}

@test "interface_map_literal_assignment_goroutines" {
    run_test "tests/interface_map_literal_assignment_goroutines"
}

@test "interface_map_values_print_type" {
    run_test "tests/interface_map_values_print_type"
}

@test "interface_map_values_print_type_goroutines" {
    run_test "tests/interface_map_values_print_type_goroutines"
}

@test "interface_method_from_embedded_struct_mutates" {
    run_test "tests/interface_method_from_embedded_struct_mutates"
}

@test "interface_method_nil_argument" {
    run_test "tests/interface_method_nil_argument"
}

@test "interface_methods_with_blank_parameters" {
    run_test "tests/interface_methods_with_blank_parameters"
}

@test "interface_methods_with_blank_parameters_goroutines" {
    run_test "tests/interface_methods_with_blank_parameters_goroutines"
}

@test "interface_methods_with_several_adapters" {
    run_test "tests/interface_methods_with_several_adapters"
}

@test "interface_mutating_method_dispatch" {
    run_test "tests/interface_mutating_method_dispatch"
}

@test "interface_nil_print_and_defined_rows" {
    run_test "tests/interface_nil_print_and_defined_rows"
}

@test "interface_parameters_are_copies" {
    run_test "tests/interface_parameters_are_copies"
}

@test "interface_parameters_are_copies_goroutines" {
    run_test "tests/interface_parameters_are_copies_goroutines"
}

@test "interface_pointer_prints_pointee" {
    run_test "tests/interface_pointer_prints_pointee"
}

@test "interface_pointer_prints_pointee_goroutines" {
    run_test "tests/interface_pointer_prints_pointee_goroutines"
}

@test "interface_pointer_shapes_print" {
    run_test "tests/interface_pointer_shapes_print"
}

@test "interface_range_print_and_row_compare" {
    run_test "tests/interface_range_print_and_row_compare"
}

@test "interface_range_print_and_row_compare_goroutines" {
    run_test "tests/interface_range_print_and_row_compare_goroutines"
}

@test "interface_read_through_pointer" {
    run_test "tests/interface_read_through_pointer"
}

@test "interface_results_copied" {
    run_test "tests/interface_results_copied"
}

@test "interface_results_copied_goroutines" {
    run_test "tests/interface_results_copied_goroutines"
}

@test "interface_satisfied_across_unrelated_packages" {
    run_test "tests/interface_satisfied_across_unrelated_packages"
}

@test "interface_satisfied_across_unrelated_packages_goroutines" {
    run_test "tests/interface_satisfied_across_unrelated_packages_goroutines"
}

@test "interface_slice_element_argument" {
    run_test "tests/interface_slice_element_argument"
}

@test "interface_slice_element_argument_goroutines" {
    run_test "tests/interface_slice_element_argument_goroutines"
}

@test "interface_slice_element_assertion_comma_ok" {
    run_test "tests/interface_slice_element_assertion_comma_ok"
}

@test "interface_slice_element_assertion_comma_ok_goroutines" {
    run_test "tests/interface_slice_element_assertion_comma_ok_goroutines"
}

@test "interface_slice_index_arg" {
    run_test "tests/interface_slice_index_arg"
}

@test "interface_slice_index_var_decl" {
    run_test "tests/interface_slice_index_var_decl"
}

@test "interface_slice_literal_concrete_elems" {
    run_test "tests/interface_slice_literal_concrete_elems"
}

@test "interface_slice_literal_long" {
    run_test "tests/interface_slice_literal_long"
}

@test "interface_slice_literal_long_goroutines" {
    run_test "tests/interface_slice_literal_long_goroutines"
}

@test "interface_slice_method_call" {
    run_test "tests/interface_slice_method_call"
}

@test "interface_slice_nil_element" {
    run_test "tests/interface_slice_nil_element"
}

@test "interface_switches_with_nil_cases" {
    run_test "tests/interface_switches_with_nil_cases"
}

@test "interface_switches_with_nil_cases_goroutines" {
    run_test "tests/interface_switches_with_nil_cases_goroutines"
}

@test "interface_trait_renames_by_owner_dependency" {
    run_test "tests/interface_trait_renames_by_owner_dependency"
}

@test "interface_type_name_embedded_and_func" {
    run_test "tests/interface_type_name_embedded_and_func"
}

@test "interface_value_asserts_to_stringer" {
    run_test "tests/interface_value_asserts_to_stringer"
}

@test "interface_value_asserts_to_stringer_goroutines" {
    run_test "tests/interface_value_asserts_to_stringer_goroutines"
}

@test "interface_value_into_any" {
    run_test "tests/interface_value_into_any"
}

@test "interface_value_into_any_goroutines" {
    run_test "tests/interface_value_into_any_goroutines"
}

@test "interface_values_are_copied" {
    run_test "tests/interface_values_are_copied"
}

@test "interface_values_are_copied_goroutines" {
    run_test "tests/interface_values_are_copied_goroutines"
}

@test "interface_values_read_from_maps_are_copies" {
    run_test "tests/interface_values_read_from_maps_are_copies"
}

@test "interface_values_read_from_maps_are_copies_goroutines" {
    run_test "tests/interface_values_read_from_maps_are_copies_goroutines"
}

@test "interface_values_returned_into_named_results" {
    run_test "tests/interface_values_returned_into_named_results"
}

@test "interface_values_returned_into_named_results_goroutines" {
    run_test "tests/interface_values_returned_into_named_results_goroutines"
}

@test "interfaces_basic" {
    run_test "tests/interfaces_basic"
}

@test "interfaces_compared_with_concrete_values" {
    run_test "tests/interfaces_compared_with_concrete_values"
}

@test "interfaces_embedding_io_writer" {
    run_test "tests/interfaces_embedding_io_writer"
}

@test "interfaces_named_like_rust_imports" {
    run_test "tests/interfaces_named_like_rust_imports"
}

@test "interfaces_named_like_rust_imports_adapters" {
    run_test "tests/interfaces_named_like_rust_imports_adapters"
}

@test "interfaces_named_like_rust_imports_dependency" {
    run_test "tests/interfaces_named_like_rust_imports_dependency"
}

@test "interfaces_named_like_rust_imports_embedded" {
    run_test "tests/interfaces_named_like_rust_imports_embedded"
}

@test "interfaces_named_like_rust_imports_goroutines" {
    run_test "tests/interfaces_named_like_rust_imports_goroutines"
}

@test "interfaces_named_like_rust_imports_transitive" {
    run_test "tests/interfaces_named_like_rust_imports_transitive"
}

@test "interfaces_named_with_trailing_underscores" {
    run_test "tests/interfaces_named_with_trailing_underscores"
}

@test "interfaces_simple" {
    run_test "tests/interfaces_simple"
}

@test "inventory_report_writer" {
    run_test "tests/inventory_report_writer"
}

@test "inventory_report_writer_goroutines" {
    run_test "tests/inventory_report_writer_goroutines"
}

@test "io_string_writer_assertion" {
    run_test "tests/io_string_writer_assertion"
}

@test "io_string_writer_assertion_goroutines" {
    run_test "tests/io_string_writer_assertion_goroutines"
}

@test "iota_complex" {
    run_test "tests/iota_complex"
}

@test "iota_enums" {
    run_test "tests/iota_enums"
}

@test "iota_flags_float_constants_and_local_types" {
    run_test "tests/iota_flags_float_constants_and_local_types"
}

@test "iota_flags_float_constants_and_local_types_goroutines" {
    run_test "tests/iota_flags_float_constants_and_local_types_goroutines"
}

@test "iter_pull" {
    run_test "tests/iter_pull"
}

@test "iter_pull_goroutines" {
    run_test "tests/iter_pull_goroutines"
}

@test "json_marshal" {
    run_test "tests/json_marshal"
}

@test "json_marshal_driver_request_shape" {
    run_test "tests/json_marshal_driver_request_shape"
}

@test "json_marshal_map_field" {
    run_test "tests/json_marshal_map_field"
}

@test "json_valid" {
    run_test "tests/json_valid"
}

@test "json_valid_goroutines" {
    run_test "tests/json_valid_goroutines"
}

@test "keyed_array_literal" {
    run_test "tests/keyed_array_literal"
}

@test "keyed_literal_elements_in_source_order" {
    run_test "tests/keyed_literal_elements_in_source_order"
}

@test "labeled_statements" {
    run_test "tests/labeled_statements"
}

@test "late_address_of" {
    run_test "tests/late_address_of"
}

@test "left_operand_reads_after_both_calls" {
    run_test "tests/left_operand_reads_after_both_calls"
}

@test "left_operand_reads_after_both_calls_goroutines" {
    run_test "tests/left_operand_reads_after_both_calls_goroutines"
}

@test "legacy_octal_literals" {
    run_test "tests/legacy_octal_literals"
}

@test "legacy_octal_literals_goroutines" {
    run_test "tests/legacy_octal_literals_goroutines"
}

@test "len_call_argument" {
    run_test "tests/len_call_argument"
}

@test "len_in_composite_literals" {
    run_test "tests/len_in_composite_literals"
}

@test "len_of_asserted_strings" {
    run_test "tests/len_of_asserted_strings"
}

@test "len_of_computed_values" {
    run_test "tests/len_of_computed_values"
}

@test "len_of_computed_values_goroutines" {
    run_test "tests/len_of_computed_values_goroutines"
}

@test "len_of_pointed_arrays" {
    run_test "tests/len_of_pointed_arrays"
}

@test "len_of_pointed_arrays_goroutines" {
    run_test "tests/len_of_pointed_arrays_goroutines"
}

@test "len_short_decl" {
    run_test "tests/len_short_decl"
}

@test "len_string_literal_slice_bounds" {
    run_test "tests/len_string_literal_slice_bounds"
}

@test "len_typed_int_comparison" {
    run_test "tests/len_typed_int_comparison"
}

@test "library_example" {
    run_test "tests/library_example"
}

@test "local_concrete_stdlib_interface_return" {
    run_test "tests/local_concrete_stdlib_interface_return"
}

@test "local_const_shadows_param" {
    run_test "tests/local_const_shadows_param"
}

@test "local_const_string_slice" {
    run_test "tests/local_const_string_slice"
}

@test "local_constant_named_like_binding" {
    run_test "tests/local_constant_named_like_binding"
}

@test "local_defined_scalar_types" {
    run_test "tests/local_defined_scalar_types"
}

@test "local_defined_scalar_types_goroutines" {
    run_test "tests/local_defined_scalar_types_goroutines"
}

@test "local_defined_scalar_types_modules" {
    run_test "tests/local_defined_scalar_types_modules"
}

@test "local_function_literal_element_pointers" {
    run_test "tests/local_function_literal_element_pointers"
}

@test "local_function_literal_element_pointers_goroutines" {
    run_test "tests/local_function_literal_element_pointers_goroutines"
}

@test "local_interface_concrete_return" {
    run_test "tests/local_interface_concrete_return"
}

@test "local_interface_equality_contains" {
    run_test "tests/local_interface_equality_contains"
}

@test "local_interface_field_zero" {
    run_test "tests/local_interface_field_zero"
}

@test "local_interface_function_type_assertion" {
    run_test "tests/local_interface_function_type_assertion"
}

@test "local_interface_map_pointer_key_reboxed" {
    run_test "tests/local_interface_map_pointer_key_reboxed"
}

@test "local_interface_method_param" {
    run_test "tests/local_interface_method_param"
}

@test "local_interface_pointer_identity_equality" {
    run_test "tests/local_interface_pointer_identity_equality"
}

@test "local_interface_pointer_receiver" {
    run_test "tests/local_interface_pointer_receiver"
}

@test "local_interface_pointer_type_switch" {
    run_test "tests/local_interface_pointer_type_switch"
}

@test "local_interfaces_holding_other_packages_types" {
    run_test "tests/local_interfaces_holding_other_packages_types"
}

@test "local_interfaces_holding_other_packages_types_goroutines" {
    run_test "tests/local_interfaces_holding_other_packages_types_goroutines"
}

@test "local_large_fixed_array_zero" {
    run_test "tests/local_large_fixed_array_zero"
}

@test "local_named_basic_conversions" {
    run_test "tests/local_named_basic_conversions"
}

@test "local_scalar_types_in_var_initializers_dependency" {
    run_test "tests/local_scalar_types_in_var_initializers_dependency"
}

@test "local_scalar_types_sharing_names" {
    run_test "tests/local_scalar_types_sharing_names"
}

@test "local_scalar_types_sharing_names_dependency" {
    run_test "tests/local_scalar_types_sharing_names_dependency"
}

@test "local_scalar_types_sharing_names_goroutines" {
    run_test "tests/local_scalar_types_sharing_names_goroutines"
}

@test "local_shadows_package_constant" {
    run_test "tests/local_shadows_package_constant"
}

@test "local_struct_function_values" {
    run_test "tests/local_struct_function_values"
}

@test "local_struct_function_values_goroutines" {
    run_test "tests/local_struct_function_values_goroutines"
}

@test "local_struct_map_key" {
    run_test "tests/local_struct_map_key"
}

@test "local_struct_map_key_goroutines" {
    run_test "tests/local_struct_map_key_goroutines"
}

@test "local_struct_types_holding_each_other" {
    run_test "tests/local_struct_types_holding_each_other"
}

@test "local_struct_types_holding_each_other_goroutines" {
    run_test "tests/local_struct_types_holding_each_other_goroutines"
}

@test "local_struct_values_compare_in_interfaces" {
    run_test "tests/local_struct_values_compare_in_interfaces"
}

@test "local_struct_values_compare_in_interfaces_goroutines" {
    run_test "tests/local_struct_values_compare_in_interfaces_goroutines"
}

@test "local_sync_mutex_forms" {
    run_test "tests/local_sync_mutex_forms"
}

@test "local_type_arguments_of_generics" {
    run_test "tests/local_type_arguments_of_generics"
}

@test "local_type_arguments_of_generics_goroutines" {
    run_test "tests/local_type_arguments_of_generics_goroutines"
}

@test "local_type_named_like_runtime_helper" {
    run_test "tests/local_type_named_like_runtime_helper"
}

@test "local_types_declared_after_uses" {
    run_test "tests/local_types_declared_after_uses"
}

@test "local_types_named_alike_in_generics" {
    run_test "tests/local_types_named_alike_in_generics"
}

@test "local_var_multi_names" {
    run_test "tests/local_var_multi_names"
}

@test "local_variable_copies_of_slices_maps_channels" {
    run_test "tests/local_variable_copies_of_slices_maps_channels"
}

@test "local_variable_copies_of_slices_maps_channels_goroutines" {
    run_test "tests/local_variable_copies_of_slices_maps_channels_goroutines"
}

@test "locals_named_like_functions_across_goto" {
    run_test "tests/locals_named_like_functions_across_goto"
}

@test "locals_spelled_like_functions" {
    run_test "tests/locals_spelled_like_functions"
}

@test "log_from_source" {
    run_test "tests/log_from_source"
}

@test "log_from_source_goroutines" {
    run_test "tests/log_from_source_goroutines"
}

@test "logical_four_part_condition" {
    run_test "tests/logical_four_part_condition"
}

@test "logical_short_circuit_return" {
    run_test "tests/logical_short_circuit_return"
}

@test "long_integer_expressions_goroutines" {
    run_test "tests/long_integer_expressions_goroutines"
}

@test "loop_and_switch_init_scopes" {
    run_test "tests/loop_and_switch_init_scopes"
}

@test "loop_condition_calls_before_reads" {
    run_test "tests/loop_condition_calls_before_reads"
}

@test "loop_variables_addressed_per_iteration" {
    run_test "tests/loop_variables_addressed_per_iteration"
}

@test "loop_variables_addressed_per_iteration_goroutines" {
    run_test "tests/loop_variables_addressed_per_iteration_goroutines"
}

@test "loop_variables_redeclared_in_their_bodies" {
    run_test "tests/loop_variables_redeclared_in_their_bodies"
}

@test "loop_variables_redeclared_in_their_bodies_goroutines" {
    run_test "tests/loop_variables_redeclared_in_their_bodies_goroutines"
}

@test "main_sibling_mutex_reservation" {
    run_test "tests/main_sibling_mutex_reservation"
}

@test "make_any_slice" {
    run_test "tests/make_any_slice"
}

@test "make_any_slice_goroutines" {
    run_test "tests/make_any_slice_goroutines"
}

@test "make_byte_slice_read" {
    run_test "tests/make_byte_slice_read"
}

@test "make_capacity_wrapped_call" {
    run_test "tests/make_capacity_wrapped_call"
}

@test "make_channel_capacity_out_of_range" {
    run_test "tests/make_channel_capacity_out_of_range"
}

@test "make_default_slice_type_annotation" {
    run_test "tests/make_default_slice_type_annotation"
}

@test "make_error_slice_var" {
    run_test "tests/make_error_slice_var"
}

@test "make_interface_slice" {
    run_test "tests/make_interface_slice"
}

@test "make_map_with_capacity" {
    run_test "tests/make_map_with_capacity"
}

@test "make_named_map" {
    run_test "tests/make_named_map"
}

@test "make_slice_zero_len_capacity" {
    run_test "tests/make_slice_zero_len_capacity"
}

@test "make_slices_of_defined_empty_interfaces" {
    run_test "tests/make_slices_of_defined_empty_interfaces"
}

@test "make_struct_slice_elements" {
    run_test "tests/make_struct_slice_elements"
}

@test "make_struct_slice_elements_goroutines" {
    run_test "tests/make_struct_slice_elements_goroutines"
}

@test "map_array_of_struct_keys" {
    run_test "tests/map_array_of_struct_keys"
}

@test "map_array_of_struct_keys_goroutines" {
    run_test "tests/map_array_of_struct_keys_goroutines"
}

@test "map_array_values_print" {
    run_test "tests/map_array_values_print"
}

@test "map_array_values_print_goroutines" {
    run_test "tests/map_array_values_print_goroutines"
}

@test "map_comma_ok_assignment_handle_values" {
    run_test "tests/map_comma_ok_assignment_handle_values"
}

@test "map_comma_ok_assignment_handle_values_goroutines" {
    run_test "tests/map_comma_ok_assignment_handle_values_goroutines"
}

@test "map_comma_ok_assignment_targets" {
    run_test "tests/map_comma_ok_assignment_targets"
}

@test "map_comma_ok_assignment_targets_goroutines" {
    run_test "tests/map_comma_ok_assignment_targets_goroutines"
}

@test "map_comma_ok_bool_default" {
    run_test "tests/map_comma_ok_bool_default"
}

@test "map_comma_ok_value_copy" {
    run_test "tests/map_comma_ok_value_copy"
}

@test "map_comma_ok_value_copy_goroutines" {
    run_test "tests/map_comma_ok_value_copy_goroutines"
}

@test "map_converted_numeric" {
    run_test "tests/map_converted_numeric"
}

@test "map_deletes_by_integer_variables" {
    run_test "tests/map_deletes_by_integer_variables"
}

@test "map_deletes_by_integer_variables_goroutines" {
    run_test "tests/map_deletes_by_integer_variables_goroutines"
}

@test "map_field_local_alias" {
    run_test "tests/map_field_local_alias"
}

@test "map_float_slice_values" {
    run_test "tests/map_float_slice_values"
}

@test "map_float_slice_values_dependency" {
    run_test "tests/map_float_slice_values_dependency"
}

@test "map_keys_computed_from_expressions" {
    run_test "tests/map_keys_computed_from_expressions"
}

@test "map_keys_of_untyped_constants" {
    run_test "tests/map_keys_of_untyped_constants"
}

@test "map_keys_of_untyped_constants_goroutines" {
    run_test "tests/map_keys_of_untyped_constants_goroutines"
}

@test "map_len_integer_key" {
    run_test "tests/map_len_integer_key"
}

@test "map_len_value_assignment" {
    run_test "tests/map_len_value_assignment"
}

@test "map_literal_call_values" {
    run_test "tests/map_literal_call_values"
}

@test "map_literal_call_values_goroutines" {
    run_test "tests/map_literal_call_values_goroutines"
}

@test "map_literal_defined_integer_types" {
    run_test "tests/map_literal_defined_integer_types"
}

@test "map_literal_elided_named_slice" {
    run_test "tests/map_literal_elided_named_slice"
}

@test "map_literals_of_array_values" {
    run_test "tests/map_literals_of_array_values"
}

@test "map_lookup_slice_call_argument" {
    run_test "tests/map_lookup_slice_call_argument"
}

@test "map_lookup_wrapped_call_key" {
    run_test "tests/map_lookup_wrapped_call_key"
}

@test "map_lookups_by_captured_range_values" {
    run_test "tests/map_lookups_by_captured_range_values"
}

@test "map_lookups_by_captured_range_values_goroutines" {
    run_test "tests/map_lookups_by_captured_range_values_goroutines"
}

@test "map_named_integer_values" {
    run_test "tests/map_named_integer_values"
}

@test "map_named_slice_missing_key" {
    run_test "tests/map_named_slice_missing_key"
}

@test "map_named_slice_missing_key_goroutines" {
    run_test "tests/map_named_slice_missing_key_goroutines"
}

@test "map_named_slice_parallel_lookup" {
    run_test "tests/map_named_slice_parallel_lookup"
}

@test "map_nil_assignment" {
    run_test "tests/map_nil_assignment"
}

@test "map_of_any_holds_call_results" {
    run_test "tests/map_of_any_holds_call_results"
}

@test "map_of_slices_of_maps" {
    run_test "tests/map_of_slices_of_maps"
}

@test "map_of_slices_of_maps_goroutines" {
    run_test "tests/map_of_slices_of_maps_goroutines"
}

@test "map_pointer_key_comma_ok" {
    run_test "tests/map_pointer_key_comma_ok"
}

@test "map_pointer_selector_value_assignment" {
    run_test "tests/map_pointer_selector_value_assignment"
}

@test "map_pointer_value_literal_assignment" {
    run_test "tests/map_pointer_value_literal_assignment"
}

@test "map_printer_value_string_reads_its_entry_goroutines" {
    run_test "tests/map_printer_value_string_reads_its_entry_goroutines"
}

@test "map_printers_release_the_lock_goroutines" {
    run_test "tests/map_printers_release_the_lock_goroutines"
}

@test "map_range_assigns_existing" {
    run_test "tests/map_range_assigns_existing"
}

@test "map_range_assigns_existing_goroutines" {
    run_test "tests/map_range_assigns_existing_goroutines"
}

@test "map_range_independent_values" {
    run_test "tests/map_range_independent_values"
}

@test "map_range_independent_values_goroutines" {
    run_test "tests/map_range_independent_values_goroutines"
}

@test "map_range_key_comma_ok" {
    run_test "tests/map_range_key_comma_ok"
}

@test "map_range_key_value_reuse" {
    run_test "tests/map_range_key_value_reuse"
}

@test "map_range_nested_assignment_key" {
    run_test "tests/map_range_nested_assignment_key"
}

@test "map_range_slice_values" {
    run_test "tests/map_range_slice_values"
}

@test "map_range_slice_values_goroutines" {
    run_test "tests/map_range_slice_values_goroutines"
}

@test "map_range_string_key_call_reuse" {
    run_test "tests/map_range_string_key_call_reuse"
}

@test "map_range_string_value_assignment_key" {
    run_test "tests/map_range_string_value_assignment_key"
}

@test "map_range_string_value_compare" {
    run_test "tests/map_range_string_value_compare"
}

@test "map_range_struct_key_copy" {
    run_test "tests/map_range_struct_key_copy"
}

@test "map_range_struct_key_copy_goroutines" {
    run_test "tests/map_range_struct_key_copy_goroutines"
}

@test "map_range_value_compound_assign" {
    run_test "tests/map_range_value_compound_assign"
}

@test "map_range_value_compound_assign_goroutines" {
    run_test "tests/map_range_value_compound_assign_goroutines"
}

@test "map_range_value_delete_key" {
    run_test "tests/map_range_value_delete_key"
}

@test "map_slice_append_assignment" {
    run_test "tests/map_slice_append_assignment"
}

@test "map_slice_range_value_assignment" {
    run_test "tests/map_slice_range_value_assignment"
}

@test "map_struct_pointer_key_identity" {
    run_test "tests/map_struct_pointer_key_identity"
}

@test "map_struct_values_copied_in_range_loops" {
    run_test "tests/map_struct_values_copied_in_range_loops"
}

@test "map_struct_values_copied_in_range_loops_goroutines" {
    run_test "tests/map_struct_values_copied_in_range_loops_goroutines"
}

@test "map_value_copy_semantics" {
    run_test "tests/map_value_copy_semantics"
}

@test "map_value_field_copy" {
    run_test "tests/map_value_field_copy"
}

@test "map_value_field_copy_goroutines" {
    run_test "tests/map_value_field_copy_goroutines"
}

@test "map_value_handle_return" {
    run_test "tests/map_value_handle_return"
}

@test "map_value_map_lookup_range" {
    run_test "tests/map_value_map_lookup_range"
}

@test "map_values_of_defined_integer_types" {
    run_test "tests/map_values_of_defined_integer_types"
}

@test "map_values_of_defined_integer_types_from_other_values" {
    run_test "tests/map_values_of_defined_integer_types_from_other_values"
}

@test "map_values_of_defined_integer_types_goroutines" {
    run_test "tests/map_values_of_defined_integer_types_goroutines"
}

@test "map_wrapped_key_append_reuse" {
    run_test "tests/map_wrapped_key_append_reuse"
}

@test "maps_agree_with_a_model" {
    run_test "tests/maps_agree_with_a_model"
}

@test "maps_basic" {
    run_test "tests/maps_basic"
}

@test "maps_of_interface_values" {
    run_test "tests/maps_of_interface_values"
}

@test "maps_of_interface_values_goroutines" {
    run_test "tests/maps_of_interface_values_goroutines"
}

@test "maps_operations" {
    run_test "tests/maps_operations"
}

@test "math_big_from_source" {
    run_test "tests/math_big_from_source"
}

@test "math_from_source" {
    run_test "tests/math_from_source"
}

@test "math_rand_seeded_sequences" {
    run_test "tests/math_rand_seeded_sequences"
}

@test "math_rand_v2_from_source" {
    run_test "tests/math_rand_v2_from_source"
}

@test "math_rand_v2_from_source_goroutines" {
    run_test "tests/math_rand_v2_from_source_goroutines"
}

@test "method_address_local_pointer_arg" {
    run_test "tests/method_address_local_pointer_arg"
}

@test "method_any_argument" {
    run_test "tests/method_any_argument"
}

@test "method_call_args_read_receiver" {
    run_test "tests/method_call_args_read_receiver"
}

@test "method_call_args_read_receiver_goroutines" {
    run_test "tests/method_call_args_read_receiver_goroutines"
}

@test "method_call_arguments_change_receiver" {
    run_test "tests/method_call_arguments_change_receiver"
}

@test "method_call_arguments_change_receiver_goroutines" {
    run_test "tests/method_call_arguments_change_receiver_goroutines"
}

@test "method_call_on_received_interface" {
    run_test "tests/method_call_on_received_interface"
}

@test "method_call_struct_field_pointer" {
    run_test "tests/method_call_struct_field_pointer"
}

@test "method_calls_on_defined_collections_from_maps" {
    run_test "tests/method_calls_on_defined_collections_from_maps"
}

@test "method_calls_on_received_errors" {
    run_test "tests/method_calls_on_received_errors"
}

@test "method_case_collision" {
    run_test "tests/method_case_collision"
}

@test "method_chains_call_in_order" {
    run_test "tests/method_chains_call_in_order"
}

@test "method_chains_call_in_order_goroutines" {
    run_test "tests/method_chains_call_in_order_goroutines"
}

@test "method_closure_receiver_capture" {
    run_test "tests/method_closure_receiver_capture"
}

@test "method_expression_arguments_change_receiver" {
    run_test "tests/method_expression_arguments_change_receiver"
}

@test "method_expression_arguments_change_receiver_goroutines" {
    run_test "tests/method_expression_arguments_change_receiver_goroutines"
}

@test "method_expression_calls" {
    run_test "tests/method_expression_calls"
}

@test "method_expression_calls_goroutines" {
    run_test "tests/method_expression_calls_goroutines"
}

@test "method_expressions_and_anonymous_struct_equality" {
    run_test "tests/method_expressions_and_anonymous_struct_equality"
}

@test "method_expressions_and_anonymous_struct_equality_goroutines" {
    run_test "tests/method_expressions_and_anonymous_struct_equality_goroutines"
}

@test "method_func_literal_argument" {
    run_test "tests/method_func_literal_argument"
}

@test "method_nil_pointer_argument" {
    run_test "tests/method_nil_pointer_argument"
}

@test "method_on_function_type" {
    run_test "tests/method_on_function_type"
}

@test "method_receiver_calls" {
    run_test "tests/method_receiver_calls"
}

@test "method_receiver_goroutine_capture" {
    run_test "tests/method_receiver_goroutine_capture"
}

@test "method_slice_literal_argument" {
    run_test "tests/method_slice_literal_argument"
}

@test "method_value_pointer_receiver" {
    run_test "tests/method_value_pointer_receiver"
}

@test "method_values_copy_their_receiver" {
    run_test "tests/method_values_copy_their_receiver"
}

@test "method_values_copy_their_receiver_goroutines" {
    run_test "tests/method_values_copy_their_receiver_goroutines"
}

@test "method_values_packed_into_variadic_func_types" {
    run_test "tests/method_values_packed_into_variadic_func_types"
}

@test "method_values_packed_into_variadic_func_types_goroutines" {
    run_test "tests/method_values_packed_into_variadic_func_types_goroutines"
}

@test "methods" {
    run_test "tests/methods"
}

@test "methods_basic" {
    run_test "tests/methods_basic"
}

@test "methods_called_through_dereferenced_pointers" {
    run_test "tests/methods_called_through_dereferenced_pointers"
}

@test "methods_called_through_dereferenced_pointers_goroutines" {
    run_test "tests/methods_called_through_dereferenced_pointers_goroutines"
}

@test "mixed_output" {
    run_test "tests/mixed_output"
}

@test "multi_file_method_interface_impl" {
    run_test "tests/multi_file_method_interface_impl"
}

@test "multi_value_call_as_arguments" {
    run_test "tests/multi_value_call_as_arguments"
}

@test "multi_value_call_as_arguments_goroutines" {
    run_test "tests/multi_value_call_as_arguments_goroutines"
}

@test "multi_value_call_receiver_order" {
    run_test "tests/multi_value_call_receiver_order"
}

@test "multiple_assignment_targets_read_before_stores" {
    run_test "tests/multiple_assignment_targets_read_before_stores"
}

@test "multiple_results_read_from_the_same_value" {
    run_test "tests/multiple_results_read_from_the_same_value"
}

@test "multiple_results_read_from_the_same_value_goroutines" {
    run_test "tests/multiple_results_read_from_the_same_value_goroutines"
}

@test "multiple_returns" {
    run_test "tests/multiple_returns"
}

@test "mutex_counter" {
    run_test "tests/mutex_counter"
}

@test "mutex_defer_unlock_closure_in_loop" {
    run_test "tests/mutex_defer_unlock_closure_in_loop"
}

@test "mutex_direct_unlock" {
    run_test "tests/mutex_direct_unlock"
}

@test "mutex_guard_method_call" {
    run_test "tests/mutex_guard_method_call"
}

@test "mutex_locked_in_a_block_until_return" {
    run_test "tests/mutex_locked_in_a_block_until_return"
}

@test "mutex_unlock_in_terminating_branch" {
    run_test "tests/mutex_unlock_in_terminating_branch"
}

@test "mutexes_locked_in_loops_through_pointers" {
    run_test "tests/mutexes_locked_in_loops_through_pointers"
}

@test "mutexes_locked_in_range_loops" {
    run_test "tests/mutexes_locked_in_range_loops"
}

@test "named_array_literals_and_equality" {
    run_test "tests/named_array_literals_and_equality"
}

@test "named_array_literals_and_equality_goroutines" {
    run_test "tests/named_array_literals_and_equality_goroutines"
}

@test "named_array_value_copy" {
    run_test "tests/named_array_value_copy"
}

@test "named_array_value_copy_goroutines" {
    run_test "tests/named_array_value_copy_goroutines"
}

@test "named_basic_value_in_interface" {
    run_test "tests/named_basic_value_in_interface"
}

@test "named_basic_value_in_interface_goroutines" {
    run_test "tests/named_basic_value_in_interface_goroutines"
}

@test "named_channel_results" {
    run_test "tests/named_channel_results"
}

@test "named_collection_assertion_operands" {
    run_test "tests/named_collection_assertion_operands"
}

@test "named_collection_assertion_operands_goroutines" {
    run_test "tests/named_collection_assertion_operands_goroutines"
}

@test "named_collection_stringers" {
    run_test "tests/named_collection_stringers"
}

@test "named_collection_stringers_goroutines" {
    run_test "tests/named_collection_stringers_goroutines"
}

@test "named_const_method_call" {
    run_test "tests/named_const_method_call"
}

@test "named_empty_interfaces" {
    run_test "tests/named_empty_interfaces"
}

@test "named_float_string_bool_values" {
    run_test "tests/named_float_string_bool_values"
}

@test "named_float_string_bool_values_goroutines" {
    run_test "tests/named_float_string_bool_values_goroutines"
}

@test "named_func_return_defer" {
    run_test "tests/named_func_return_defer"
}

@test "named_func_type_interface_param" {
    run_test "tests/named_func_type_interface_param"
}

@test "named_func_type_slice_calls" {
    run_test "tests/named_func_type_slice_calls"
}

@test "named_func_type_slice_calls_goroutines" {
    run_test "tests/named_func_type_slice_calls_goroutines"
}

@test "named_int_constants_print_through_string" {
    run_test "tests/named_int_constants_print_through_string"
}

@test "named_int_constants_print_through_string_goroutines" {
    run_test "tests/named_int_constants_print_through_string_goroutines"
}

@test "named_int_sub_assign" {
    run_test "tests/named_int_sub_assign"
}

@test "named_integer_arithmetic_in_interfaces" {
    run_test "tests/named_integer_arithmetic_in_interfaces"
}

@test "named_integer_arithmetic_in_interfaces_goroutines" {
    run_test "tests/named_integer_arithmetic_in_interfaces_goroutines"
}

@test "named_integer_arithmetic_returns_named" {
    run_test "tests/named_integer_arithmetic_returns_named"
}

@test "named_integer_bitwise_xor_assign" {
    run_test "tests/named_integer_bitwise_xor_assign"
}

@test "named_integer_const_arguments" {
    run_test "tests/named_integer_const_arguments"
}

@test "named_integer_const_array_literal" {
    run_test "tests/named_integer_const_array_literal"
}

@test "named_integer_const_compound_assign" {
    run_test "tests/named_integer_const_compound_assign"
}

@test "named_integer_conversion" {
    run_test "tests/named_integer_conversion"
}

@test "named_integer_incdec" {
    run_test "tests/named_integer_incdec"
}

@test "named_integer_index" {
    run_test "tests/named_integer_index"
}

@test "named_integer_negative_index" {
    run_test "tests/named_integer_negative_index"
}

@test "named_integer_receiver_reassign_and_zero" {
    run_test "tests/named_integer_receiver_reassign_and_zero"
}

@test "named_integer_receiver_reassign_and_zero_goroutines" {
    run_test "tests/named_integer_receiver_reassign_and_zero_goroutines"
}

@test "named_integer_unary_minus_returns_interface" {
    run_test "tests/named_integer_unary_minus_returns_interface"
}

@test "named_interface_struct_equality" {
    run_test "tests/named_interface_struct_equality"
}

@test "named_interface_struct_equality_goroutines" {
    run_test "tests/named_interface_struct_equality_goroutines"
}

@test "named_map_field_zero_len" {
    run_test "tests/named_map_field_zero_len"
}

@test "named_map_receiver_assign" {
    run_test "tests/named_map_receiver_assign"
}

@test "named_nested_collection_append" {
    run_test "tests/named_nested_collection_append"
}

@test "named_nested_collection_append_goroutines" {
    run_test "tests/named_nested_collection_append_goroutines"
}

@test "named_nested_slice_prints" {
    run_test "tests/named_nested_slice_prints"
}

@test "named_nested_slice_prints_goroutines" {
    run_test "tests/named_nested_slice_prints_goroutines"
}

@test "named_pointer_defer_return" {
    run_test "tests/named_pointer_defer_return"
}

@test "named_results_shadowed_before_deferred_returns" {
    run_test "tests/named_results_shadowed_before_deferred_returns"
}

@test "named_results_shadowed_before_deferred_returns_goroutines" {
    run_test "tests/named_results_shadowed_before_deferred_returns_goroutines"
}

@test "named_scalar_conversion_method_receiver" {
    run_test "tests/named_scalar_conversion_method_receiver"
}

@test "named_scalar_conversion_method_receiver_goroutines" {
    run_test "tests/named_scalar_conversion_method_receiver_goroutines"
}

@test "named_scalar_copies_are_values" {
    run_test "tests/named_scalar_copies_are_values"
}

@test "named_scalar_copies_are_values_goroutines" {
    run_test "tests/named_scalar_copies_are_values_goroutines"
}

@test "named_scalars_sent_on_channels" {
    run_test "tests/named_scalars_sent_on_channels"
}

@test "named_scalars_sent_on_channels_goroutines" {
    run_test "tests/named_scalars_sent_on_channels_goroutines"
}

@test "named_slice_field_method_argument" {
    run_test "tests/named_slice_field_method_argument"
}

@test "named_slice_methods" {
    run_test "tests/named_slice_methods"
}

@test "named_slice_parameters" {
    run_test "tests/named_slice_parameters"
}

@test "named_slice_pointer_append" {
    run_test "tests/named_slice_pointer_append"
}

@test "named_slice_pointer_receiver_push" {
    run_test "tests/named_slice_pointer_receiver_push"
}

@test "named_slices_print_and_nested_index" {
    run_test "tests/named_slices_print_and_nested_index"
}

@test "named_slices_print_and_nested_index_goroutines" {
    run_test "tests/named_slices_print_and_nested_index_goroutines"
}

@test "named_string_conversions" {
    run_test "tests/named_string_conversions"
}

@test "named_string_receiver_conversion" {
    run_test "tests/named_string_receiver_conversion"
}

@test "named_type_comparisons" {
    run_test "tests/named_type_comparisons"
}

@test "named_type_over_named_basic" {
    run_test "tests/named_type_over_named_basic"
}

@test "named_type_over_struct_fields" {
    run_test "tests/named_type_over_struct_fields"
}

@test "named_types_methods" {
    run_test "tests/named_types_methods"
}

@test "names_ending_in_local" {
    run_test "tests/names_ending_in_local"
}

@test "nans_from_arithmetic_on_constants" {
    run_test "tests/nans_from_arithmetic_on_constants"
}

@test "native_struct_field_offset" {
    run_test "tests/native_struct_field_offset"
}

@test "negative_named_integer_conversions" {
    run_test "tests/negative_named_integer_conversions"
}

@test "negative_named_integer_conversions_goroutines" {
    run_test "tests/negative_named_integer_conversions_goroutines"
}

@test "nested_any_slice_in_interface" {
    run_test "tests/nested_any_slice_in_interface"
}

@test "nested_any_slice_in_interface_goroutines" {
    run_test "tests/nested_any_slice_in_interface_goroutines"
}

@test "nested_any_slice_literals" {
    run_test "tests/nested_any_slice_literals"
}

@test "nested_any_slice_literals_goroutines" {
    run_test "tests/nested_any_slice_literals_goroutines"
}

@test "nested_any_slice_stringer_reads_table_goroutines" {
    run_test "tests/nested_any_slice_stringer_reads_table_goroutines"
}

@test "nested_closure_type_assert_capture" {
    run_test "tests/nested_closure_type_assert_capture"
}

@test "nested_embedding" {
    run_test "tests/nested_embedding"
}

@test "nested_map_assignment_order" {
    run_test "tests/nested_map_assignment_order"
}

@test "nested_map_assignment_order_goroutines" {
    run_test "tests/nested_map_assignment_order_goroutines"
}

@test "nested_pointer_slice_field_display" {
    run_test "tests/nested_pointer_slice_field_display"
}

@test "nested_slice_array_append" {
    run_test "tests/nested_slice_array_append"
}

@test "nested_slice_element_updates" {
    run_test "tests/nested_slice_element_updates"
}

@test "nested_slice_element_updates_goroutines" {
    run_test "tests/nested_slice_element_updates_goroutines"
}

@test "nested_struct_array_print" {
    run_test "tests/nested_struct_array_print"
}

@test "nested_struct_array_print_goroutines" {
    run_test "tests/nested_struct_array_print_goroutines"
}

@test "nested_struct_equality" {
    run_test "tests/nested_struct_equality"
}

@test "nested_struct_equality_goroutines" {
    run_test "tests/nested_struct_equality_goroutines"
}

@test "nested_structures" {
    run_test "tests/nested_structures"
}

@test "net_url_from_source" {
    run_test "tests/net_url_from_source"
}

@test "net_url_from_source_goroutines" {
    run_test "tests/net_url_from_source_goroutines"
}

@test "nil_any_elements" {
    run_test "tests/nil_any_elements"
}

@test "nil_any_elements_goroutines" {
    run_test "tests/nil_any_elements_goroutines"
}

@test "nil_any_slice_in_interface" {
    run_test "tests/nil_any_slice_in_interface"
}

@test "nil_any_slice_in_interface_goroutines" {
    run_test "tests/nil_any_slice_in_interface_goroutines"
}

@test "nil_array_pointer_range" {
    run_test "tests/nil_array_pointer_range"
}

@test "nil_array_pointer_range_goroutines" {
    run_test "tests/nil_array_pointer_range_goroutines"
}

@test "nil_basic" {
    run_test "tests/nil_basic"
}

@test "nil_defined_slices_resliced" {
    run_test "tests/nil_defined_slices_resliced"
}

@test "nil_empty_interface_argument" {
    run_test "tests/nil_empty_interface_argument"
}

@test "nil_empty_interface_argument_goroutines" {
    run_test "tests/nil_empty_interface_argument_goroutines"
}

@test "nil_interface_to_other_interface" {
    run_test "tests/nil_interface_to_other_interface"
}

@test "nil_interface_to_other_interface_goroutines" {
    run_test "tests/nil_interface_to_other_interface_goroutines"
}

@test "nil_list_len_concurrent" {
    run_test "tests/nil_list_len_concurrent"
}

@test "nil_map_writes_panic" {
    run_test "tests/nil_map_writes_panic"
}

@test "nil_map_writes_panic_goroutines" {
    run_test "tests/nil_map_writes_panic_goroutines"
}

@test "nil_mutex_pointer_fields" {
    run_test "tests/nil_mutex_pointer_fields"
}

@test "nil_mutex_pointer_fields_goroutines" {
    run_test "tests/nil_mutex_pointer_fields_goroutines"
}

@test "nil_on_the_left_of_comparisons" {
    run_test "tests/nil_on_the_left_of_comparisons"
}

@test "nil_passed_for_defined_collections" {
    run_test "tests/nil_passed_for_defined_collections"
}

@test "nil_pointer_elements_of_literals" {
    run_test "tests/nil_pointer_elements_of_literals"
}

@test "nil_pointer_elements_of_literals_goroutines" {
    run_test "tests/nil_pointer_elements_of_literals_goroutines"
}

@test "nil_pointer_fields_print_through_string" {
    run_test "tests/nil_pointer_fields_print_through_string"
}

@test "nil_pointer_map_key" {
    run_test "tests/nil_pointer_map_key"
}

@test "nil_pointer_map_key_goroutines" {
    run_test "tests/nil_pointer_map_key_goroutines"
}

@test "nil_pointer_receiver_methods" {
    run_test "tests/nil_pointer_receiver_methods"
}

@test "nil_pointer_receiver_methods_goroutines" {
    run_test "tests/nil_pointer_receiver_methods_goroutines"
}

@test "nil_pointers_sent_on_channels" {
    run_test "tests/nil_pointers_sent_on_channels"
}

@test "nil_pointers_sent_on_channels_goroutines" {
    run_test "tests/nil_pointers_sent_on_channels_goroutines"
}

@test "nil_receiver_handed_to_nil_aware_methods" {
    run_test "tests/nil_receiver_handed_to_nil_aware_methods"
}

@test "nil_receiver_method_in_other_file" {
    run_test "tests/nil_receiver_method_in_other_file"
}

@test "nil_receiver_method_on_reassigned_range_value" {
    run_test "tests/nil_receiver_method_on_reassigned_range_value"
}

@test "nil_receiver_methods" {
    run_test "tests/nil_receiver_methods"
}

@test "nil_receiver_methods_goroutines" {
    run_test "tests/nil_receiver_methods_goroutines"
}

@test "nil_receiver_unsafe_pointer_result" {
    run_test "tests/nil_receiver_unsafe_pointer_result"
}

@test "nil_receiver_walked_through_copy" {
    run_test "tests/nil_receiver_walked_through_copy"
}

@test "nil_receiver_walked_through_copy_goroutines" {
    run_test "tests/nil_receiver_walked_through_copy_goroutines"
}

@test "nil_scalar_pointers_in_fields_print" {
    run_test "tests/nil_scalar_pointers_in_fields_print"
}

@test "nil_scalar_pointers_in_fields_print_goroutines" {
    run_test "tests/nil_scalar_pointers_in_fields_print_goroutines"
}

@test "nil_scalar_pointers_print" {
    run_test "tests/nil_scalar_pointers_print"
}

@test "nil_scalar_pointers_print_goroutines" {
    run_test "tests/nil_scalar_pointers_print_goroutines"
}

@test "nil_slice_copies" {
    run_test "tests/nil_slice_copies"
}

@test "nil_slice_copies_goroutines" {
    run_test "tests/nil_slice_copies_goroutines"
}

@test "nil_slice_fields" {
    run_test "tests/nil_slice_fields"
}

@test "nil_slice_fields_goroutines" {
    run_test "tests/nil_slice_fields_goroutines"
}

@test "nil_slice_fields_printed_with_verbs" {
    run_test "tests/nil_slice_fields_printed_with_verbs"
}

@test "nil_slices_appended_as_elements" {
    run_test "tests/nil_slices_appended_as_elements"
}

@test "nil_slices_appended_as_elements_goroutines" {
    run_test "tests/nil_slices_appended_as_elements_goroutines"
}

@test "nil_slices_read_from_containers" {
    run_test "tests/nil_slices_read_from_containers"
}

@test "nil_slices_read_from_containers_goroutines" {
    run_test "tests/nil_slices_read_from_containers_goroutines"
}

@test "non_blocking_channels" {
    run_test "tests/non_blocking_channels"
}

@test "non_utf8_string_constants_as_bytes" {
    run_test "tests/non_utf8_string_constants_as_bytes"
}

@test "numeric_conversion_literals" {
    run_test "tests/numeric_conversion_literals"
}

@test "one_statement_reads_a_variable_twice" {
    run_test "tests/one_statement_reads_a_variable_twice"
}

@test "one_statement_reads_a_variable_twice_goroutines" {
    run_test "tests/one_statement_reads_a_variable_twice_goroutines"
}

@test "operator_precedence_mixed_levels" {
    run_test "tests/operator_precedence_mixed_levels"
}

@test "operator_precedence_mixed_levels_goroutines" {
    run_test "tests/operator_precedence_mixed_levels_goroutines"
}

@test "os_args" {
    run_test "tests/os_args"
}

@test "os_create_write" {
    run_test "tests/os_create_write"
}

@test "os_create_write_plain" {
    run_test "tests/os_create_write_plain"
}

@test "os_executable" {
    run_test "tests/os_executable"
}

@test "os_executable_goroutines" {
    run_test "tests/os_executable_goroutines"
}

@test "os_file_direct_close" {
    run_test "tests/os_file_direct_close"
}

@test "os_file_direct_read" {
    run_test "tests/os_file_direct_read"
}

@test "os_file_handle_reassignment" {
    run_test "tests/os_file_handle_reassignment"
}

@test "os_file_readcloser_assignment" {
    run_test "tests/os_file_readcloser_assignment"
}

@test "os_fs_sentinel_errors" {
    run_test "tests/os_fs_sentinel_errors"
}

@test "os_fs_sentinel_errors_goroutines" {
    run_test "tests/os_fs_sentinel_errors_goroutines"
}

@test "os_hostname" {
    run_test "tests/os_hostname"
}

@test "os_hostname_goroutines" {
    run_test "tests/os_hostname_goroutines"
}

@test "os_open_path_error" {
    run_test "tests/os_open_path_error"
}

@test "os_open_path_error_goroutines" {
    run_test "tests/os_open_path_error_goroutines"
}

@test "os_readdir_filepath" {
    run_test "tests/os_readdir_filepath"
}

@test "os_stat_fileinfo_isdir" {
    run_test "tests/os_stat_fileinfo_isdir"
}

@test "os_stdout_as_writer" {
    run_test "tests/os_stdout_as_writer"
}

@test "os_stdout_as_writer_goroutines" {
    run_test "tests/os_stdout_as_writer_goroutines"
}

@test "os_stdout_pointer_variables" {
    run_test "tests/os_stdout_pointer_variables"
}

@test "os_stdout_pointer_variables_goroutines" {
    run_test "tests/os_stdout_pointer_variables_goroutines"
}

@test "other_package_constants_of_defined_types" {
    run_test "tests/other_package_constants_of_defined_types"
}

@test "other_package_constants_of_defined_types_goroutines" {
    run_test "tests/other_package_constants_of_defined_types_goroutines"
}

@test "other_package_struct_alias_literals" {
    run_test "tests/other_package_struct_alias_literals"
}

@test "other_package_struct_alias_literals_goroutines" {
    run_test "tests/other_package_struct_alias_literals_goroutines"
}

@test "other_package_struct_values_copied" {
    run_test "tests/other_package_struct_values_copied"
}

@test "other_package_struct_values_copied_goroutines" {
    run_test "tests/other_package_struct_values_copied_goroutines"
}

@test "other_package_structs_as_map_keys" {
    run_test "tests/other_package_structs_as_map_keys"
}

@test "other_package_structs_as_map_keys_goroutines" {
    run_test "tests/other_package_structs_as_map_keys_goroutines"
}

@test "other_package_variables_assigned_and_read" {
    run_test "tests/other_package_variables_assigned_and_read"
}

@test "other_package_variables_assigned_and_read_goroutines" {
    run_test "tests/other_package_variables_assigned_and_read_goroutines"
}

@test "package_any_value_from_caller" {
    run_test "tests/package_any_value_from_caller"
}

@test "package_any_value_from_caller_goroutines" {
    run_test "tests/package_any_value_from_caller_goroutines"
}

@test "package_array_slices_share_elements" {
    run_test "tests/package_array_slices_share_elements"
}

@test "package_array_slices_share_elements_goroutines" {
    run_test "tests/package_array_slices_share_elements_goroutines"
}

@test "package_channel_variable" {
    run_test "tests/package_channel_variable"
}

@test "package_const_lowercase_condition" {
    run_test "tests/package_const_lowercase_condition"
}

@test "package_context_shared_helper" {
    run_test "tests/package_context_shared_helper"
}

@test "package_function_array_literal_argument" {
    run_test "tests/package_function_array_literal_argument"
}

@test "package_function_nil_slice_argument" {
    run_test "tests/package_function_nil_slice_argument"
}

@test "package_function_selector_value_assignment" {
    run_test "tests/package_function_selector_value_assignment"
}

@test "package_function_type_conversion" {
    run_test "tests/package_function_type_conversion"
}

@test "package_function_value_method_call" {
    run_test "tests/package_function_value_method_call"
}

@test "package_function_values_assigned" {
    run_test "tests/package_function_values_assigned"
}

@test "package_generic_scalar_results" {
    run_test "tests/package_generic_scalar_results"
}

@test "package_generic_scalar_results_goroutines" {
    run_test "tests/package_generic_scalar_results_goroutines"
}

@test "package_global_address" {
    run_test "tests/package_global_address"
}

@test "package_global_address_goroutines" {
    run_test "tests/package_global_address_goroutines"
}

@test "package_global_anonymous_struct_array" {
    run_test "tests/package_global_anonymous_struct_array"
}

@test "package_global_any" {
    run_test "tests/package_global_any"
}

@test "package_global_any_goroutines" {
    run_test "tests/package_global_any_goroutines"
}

@test "package_global_channel_make" {
    run_test "tests/package_global_channel_make"
}

@test "package_global_comma_ok_initializers" {
    run_test "tests/package_global_comma_ok_initializers"
}

@test "package_global_error" {
    run_test "tests/package_global_error"
}

@test "package_global_map_incremental" {
    run_test "tests/package_global_map_incremental"
}

@test "package_global_map_sharing" {
    run_test "tests/package_global_map_sharing"
}

@test "package_global_map_sharing_goroutines" {
    run_test "tests/package_global_map_sharing_goroutines"
}

@test "package_global_map_snapshot" {
    run_test "tests/package_global_map_snapshot"
}

@test "package_global_multi_value_blank" {
    run_test "tests/package_global_multi_value_blank"
}

@test "package_global_named_slice" {
    run_test "tests/package_global_named_slice"
}

@test "package_global_nil_collection_assignment" {
    run_test "tests/package_global_nil_collection_assignment"
}

@test "package_global_pointer_deref" {
    run_test "tests/package_global_pointer_deref"
}

@test "package_global_pointer_nil_compare" {
    run_test "tests/package_global_pointer_nil_compare"
}

@test "package_global_pointer_slice_assign" {
    run_test "tests/package_global_pointer_slice_assign"
}

@test "package_global_readonly_pointer_method" {
    run_test "tests/package_global_readonly_pointer_method"
}

@test "package_global_shadowing" {
    run_test "tests/package_global_shadowing"
}

@test "package_global_slice_snapshot" {
    run_test "tests/package_global_slice_snapshot"
}

@test "package_global_value_arguments_goroutines" {
    run_test "tests/package_global_value_arguments_goroutines"
}

@test "package_global_value_receivers_called_in_arguments" {
    run_test "tests/package_global_value_receivers_called_in_arguments"
}

@test "package_global_value_receivers_called_in_arguments_goroutines" {
    run_test "tests/package_global_value_receivers_called_in_arguments_goroutines"
}

@test "package_importing_math_rand_v2" {
    run_test "tests/package_importing_math_rand_v2"
}

@test "package_interface_concrete_equality" {
    run_test "tests/package_interface_concrete_equality"
}

@test "package_level_waitgroup_mutex" {
    run_test "tests/package_level_waitgroup_mutex"
}

@test "package_maps_start_nil" {
    run_test "tests/package_maps_start_nil"
}

@test "package_maps_start_nil_goroutines" {
    run_test "tests/package_maps_start_nil_goroutines"
}

@test "package_method_values" {
    run_test "tests/package_method_values"
}

@test "package_method_values_goroutines" {
    run_test "tests/package_method_values_goroutines"
}

@test "package_named_const_argument" {
    run_test "tests/package_named_const_argument"
}

@test "package_named_integer_field_literal" {
    run_test "tests/package_named_integer_field_literal"
}

@test "package_named_string_conversion" {
    run_test "tests/package_named_string_conversion"
}

@test "package_nil_slice_print" {
    run_test "tests/package_nil_slice_print"
}

@test "package_nil_slice_print_goroutine" {
    run_test "tests/package_nil_slice_print_goroutine"
}

@test "package_pointer_print_and_errors" {
    run_test "tests/package_pointer_print_and_errors"
}

@test "package_pointer_print_and_errors_goroutines" {
    run_test "tests/package_pointer_print_and_errors_goroutines"
}

@test "package_pointer_value_method_calls" {
    run_test "tests/package_pointer_value_method_calls"
}

@test "package_pointer_value_method_calls_goroutines" {
    run_test "tests/package_pointer_value_method_calls_goroutines"
}

@test "package_pointers_in_interfaces" {
    run_test "tests/package_pointers_in_interfaces"
}

@test "package_pointers_in_interfaces_goroutines" {
    run_test "tests/package_pointers_in_interfaces_goroutines"
}

@test "package_selector_pointer_argument" {
    run_test "tests/package_selector_pointer_argument"
}

@test "package_selector_readonly_pointer_method" {
    run_test "tests/package_selector_readonly_pointer_method"
}

@test "package_selector_zero_values" {
    run_test "tests/package_selector_zero_values"
}

@test "package_slice_in_literals" {
    run_test "tests/package_slice_in_literals"
}

@test "package_slice_in_literals_goroutines" {
    run_test "tests/package_slice_in_literals_goroutines"
}

@test "package_stdlib_interface_argument" {
    run_test "tests/package_stdlib_interface_argument"
}

@test "package_string_const_concat_arg" {
    run_test "tests/package_string_const_concat_arg"
}

@test "package_string_const_map_key" {
    run_test "tests/package_string_const_map_key"
}

@test "package_variable_arguments_at_go_and_defer" {
    run_test "tests/package_variable_arguments_at_go_and_defer"
}

@test "package_variable_named_nil" {
    run_test "tests/package_variable_named_nil"
}

@test "package_variables_named_like_rust_variants" {
    run_test "tests/package_variables_named_like_rust_variants"
}

@test "package_variables_named_like_rust_variants_goroutines" {
    run_test "tests/package_variables_named_like_rust_variants_goroutines"
}

@test "package_variadic_import" {
    run_test "tests/package_variadic_import"
}

@test "panic_any_time_value" {
    run_test "tests/panic_any_time_value"
}

@test "panic_any_time_value_goroutines" {
    run_test "tests/panic_any_time_value_goroutines"
}

@test "panic_float_payloads_goroutines" {
    run_test "tests/panic_float_payloads_goroutines"
}

@test "panic_fmt_errorf_dynamic" {
    run_test "tests/panic_fmt_errorf_dynamic"
}

@test "panic_recover" {
    run_test "tests/panic_recover"
}

@test "panic_recover_deferred_type_switch" {
    run_test "tests/panic_recover_deferred_type_switch"
}

@test "panic_recovered_inside_deferred_call" {
    run_test "tests/panic_recovered_inside_deferred_call"
}

@test "panic_recovered_inside_deferred_call_goroutines" {
    run_test "tests/panic_recovered_inside_deferred_call_goroutines"
}

@test "panic_runs_deferred_calls" {
    run_test "tests/panic_runs_deferred_calls"
}

@test "panic_runs_deferred_calls_goroutines" {
    run_test "tests/panic_runs_deferred_calls_goroutines"
}

@test "panic_runtime_error_exit" {
    run_test "tests/panic_runtime_error_exit"
}

@test "panic_string_payloads" {
    run_test "tests/panic_string_payloads"
}

@test "panic_string_payloads_goroutines" {
    run_test "tests/panic_string_payloads_goroutines"
}

@test "panic_struct_literal_value" {
    run_test "tests/panic_struct_literal_value"
}

@test "panic_values_across_packages" {
    run_test "tests/panic_values_across_packages"
}

@test "panic_values_across_packages_goroutines" {
    run_test "tests/panic_values_across_packages_goroutines"
}

@test "panic_values_recovered_as_themselves" {
    run_test "tests/panic_values_recovered_as_themselves"
}

@test "panic_values_recovered_as_themselves_goroutines" {
    run_test "tests/panic_values_recovered_as_themselves_goroutines"
}

@test "panic_with_sprintf" {
    run_test "tests/panic_with_sprintf"
}

@test "parallel_assign_map_elements" {
    run_test "tests/parallel_assign_map_elements"
}

@test "parallel_assign_map_elements_goroutines" {
    run_test "tests/parallel_assign_map_elements_goroutines"
}

@test "parallel_assign_receiver_named_scalar_field" {
    run_test "tests/parallel_assign_receiver_named_scalar_field"
}

@test "parallel_assign_receiver_value_field_swap" {
    run_test "tests/parallel_assign_receiver_value_field_swap"
}

@test "parallel_assign_sequence_rows" {
    run_test "tests/parallel_assign_sequence_rows"
}

@test "parallel_assign_value_field_swap" {
    run_test "tests/parallel_assign_value_field_swap"
}

@test "parallel_assignment_into_interfaces_and_receivers" {
    run_test "tests/parallel_assignment_into_interfaces_and_receivers"
}

@test "parallel_assignment_lhs_evaluation_order" {
    run_test "tests/parallel_assignment_lhs_evaluation_order"
}

@test "parallel_assignment_lhs_evaluation_order_goroutines" {
    run_test "tests/parallel_assignment_lhs_evaluation_order_goroutines"
}

@test "parallel_assignment_pointer_targets" {
    run_test "tests/parallel_assignment_pointer_targets"
}

@test "parallel_assignment_pointer_targets_goroutines" {
    run_test "tests/parallel_assignment_pointer_targets_goroutines"
}

@test "parallel_assignment_swaps_slices_and_funcs" {
    run_test "tests/parallel_assignment_swaps_slices_and_funcs"
}

@test "parallel_assignment_swaps_slices_and_funcs_goroutines" {
    run_test "tests/parallel_assignment_swaps_slices_and_funcs_goroutines"
}

@test "parallel_assignments_of_parenthesized_nil" {
    run_test "tests/parallel_assignments_of_parenthesized_nil"
}

@test "parallel_assignments_of_parenthesized_nil_goroutines" {
    run_test "tests/parallel_assignments_of_parenthesized_nil_goroutines"
}

@test "parallel_assignments_of_range_values" {
    run_test "tests/parallel_assignments_of_range_values"
}

@test "parallel_assignments_of_range_values_goroutines" {
    run_test "tests/parallel_assignments_of_range_values_goroutines"
}

@test "parallel_decl_from_wrapped_fields" {
    run_test "tests/parallel_decl_from_wrapped_fields"
}

@test "parallel_declaration_reads_before_later_calls" {
    run_test "tests/parallel_declaration_reads_before_later_calls"
}

@test "parallel_define_collection_literals" {
    run_test "tests/parallel_define_collection_literals"
}

@test "parallel_define_collection_literals_goroutines" {
    run_test "tests/parallel_define_collection_literals_goroutines"
}

@test "parallel_define_evaluates_in_turn" {
    run_test "tests/parallel_define_evaluates_in_turn"
}

@test "parallel_define_evaluates_in_turn_goroutines" {
    run_test "tests/parallel_define_evaluates_in_turn_goroutines"
}

@test "parallel_defines_from_map_entries" {
    run_test "tests/parallel_defines_from_map_entries"
}

@test "parallel_slice_field_assign" {
    run_test "tests/parallel_slice_field_assign"
}

@test "param_shadows_named_scalar_type" {
    run_test "tests/param_shadows_named_scalar_type"
}

@test "parameter_reassignment" {
    run_test "tests/parameter_reassignment"
}

@test "paren_call_selectors" {
    run_test "tests/paren_call_selectors"
}

@test "paren_call_selectors_goroutines" {
    run_test "tests/paren_call_selectors_goroutines"
}

@test "parenthesized_type_declarations" {
    run_test "tests/parenthesized_type_declarations"
}

@test "parenthesized_type_declarations_goroutines" {
    run_test "tests/parenthesized_type_declarations_goroutines"
}

@test "parked_goroutines_take_channel_values_in_order" {
    run_test "tests/parked_goroutines_take_channel_values_in_order"
}

@test "parser_mode_const_expression" {
    run_test "tests/parser_mode_const_expression"
}

@test "parser_parse_file_package_imports" {
    run_test "tests/parser_parse_file_package_imports"
}

@test "plus_v_across_packages" {
    run_test "tests/plus_v_across_packages"
}

@test "plus_v_reaches_collection_elements" {
    run_test "tests/plus_v_reaches_collection_elements"
}

@test "plus_v_reaches_collection_elements_goroutines" {
    run_test "tests/plus_v_reaches_collection_elements_goroutines"
}

@test "plus_v_through_interfaces" {
    run_test "tests/plus_v_through_interfaces"
}

@test "plus_v_through_interfaces_goroutines" {
    run_test "tests/plus_v_through_interfaces_goroutines"
}

@test "pointer_assertion_of_basic_types" {
    run_test "tests/pointer_assertion_of_basic_types"
}

@test "pointer_assertion_of_basic_types_goroutines" {
    run_test "tests/pointer_assertion_of_basic_types_goroutines"
}

@test "pointer_composite_assignment" {
    run_test "tests/pointer_composite_assignment"
}

@test "pointer_conversion_shares_pointee" {
    run_test "tests/pointer_conversion_shares_pointee"
}

@test "pointer_conversion_shares_pointee_goroutines" {
    run_test "tests/pointer_conversion_shares_pointee_goroutines"
}

@test "pointer_errors_compared_by_identity" {
    run_test "tests/pointer_errors_compared_by_identity"
}

@test "pointer_errors_compared_by_identity_goroutines" {
    run_test "tests/pointer_errors_compared_by_identity_goroutines"
}

@test "pointer_field_and_element_increments" {
    run_test "tests/pointer_field_and_element_increments"
}

@test "pointer_field_and_element_increments_goroutines" {
    run_test "tests/pointer_field_and_element_increments_goroutines"
}

@test "pointer_field_handle_assignment" {
    run_test "tests/pointer_field_handle_assignment"
}

@test "pointer_field_prints_through_its_method" {
    run_test "tests/pointer_field_prints_through_its_method"
}

@test "pointer_field_prints_through_its_method_goroutines" {
    run_test "tests/pointer_field_prints_through_its_method_goroutines"
}

@test "pointer_globals_in_literals" {
    run_test "tests/pointer_globals_in_literals"
}

@test "pointer_globals_in_literals_goroutines" {
    run_test "tests/pointer_globals_in_literals_goroutines"
}

@test "pointer_in_interface_asserts_to_interface" {
    run_test "tests/pointer_in_interface_asserts_to_interface"
}

@test "pointer_in_interface_asserts_to_interface_goroutines" {
    run_test "tests/pointer_in_interface_asserts_to_interface_goroutines"
}

@test "pointer_method_on_array_element_operands" {
    run_test "tests/pointer_method_on_array_element_operands"
}

@test "pointer_method_on_array_element_operands_goroutines" {
    run_test "tests/pointer_method_on_array_element_operands_goroutines"
}

@test "pointer_method_on_defined_type_element" {
    run_test "tests/pointer_method_on_defined_type_element"
}

@test "pointer_method_on_nested_element" {
    run_test "tests/pointer_method_on_nested_element"
}

@test "pointer_method_reads_receiver_again" {
    run_test "tests/pointer_method_reads_receiver_again"
}

@test "pointer_method_reads_receiver_again_goroutines" {
    run_test "tests/pointer_method_reads_receiver_again_goroutines"
}

@test "pointer_method_value_of_receiver" {
    run_test "tests/pointer_method_value_of_receiver"
}

@test "pointer_nil_rebinds" {
    run_test "tests/pointer_nil_rebinds"
}

@test "pointer_only_string_from_dependency" {
    run_test "tests/pointer_only_string_from_dependency"
}

@test "pointer_only_string_from_dependency_goroutines" {
    run_test "tests/pointer_only_string_from_dependency_goroutines"
}

@test "pointer_only_string_in_collections" {
    run_test "tests/pointer_only_string_in_collections"
}

@test "pointer_only_string_in_collections_goroutines" {
    run_test "tests/pointer_only_string_in_collections_goroutines"
}

@test "pointer_package_global" {
    run_test "tests/pointer_package_global"
}

@test "pointer_receiver_as_pointer_value" {
    run_test "tests/pointer_receiver_as_pointer_value"
}

@test "pointer_receiver_deref_assignment" {
    run_test "tests/pointer_receiver_deref_assignment"
}

@test "pointer_receiver_handles" {
    run_test "tests/pointer_receiver_handles"
}

@test "pointer_receiver_handles_goroutines" {
    run_test "tests/pointer_receiver_handles_goroutines"
}

@test "pointer_receiver_nil_compare" {
    run_test "tests/pointer_receiver_nil_compare"
}

@test "pointer_receiver_value_copy" {
    run_test "tests/pointer_receiver_value_copy"
}

@test "pointer_results_as_interfaces" {
    run_test "tests/pointer_results_as_interfaces"
}

@test "pointer_slice_element_any_assertion" {
    run_test "tests/pointer_slice_element_any_assertion"
}

@test "pointer_slice_element_boxed_as_interface" {
    run_test "tests/pointer_slice_element_boxed_as_interface"
}

@test "pointer_slice_element_handle_assignment" {
    run_test "tests/pointer_slice_element_handle_assignment"
}

@test "pointer_slot_multiple_assignment" {
    run_test "tests/pointer_slot_multiple_assignment"
}

@test "pointer_string_calls_helper" {
    run_test "tests/pointer_string_calls_helper"
}

@test "pointer_string_reads_pointee_again" {
    run_test "tests/pointer_string_reads_pointee_again"
}

@test "pointer_string_reads_pointee_again_goroutines" {
    run_test "tests/pointer_string_reads_pointee_again_goroutines"
}

@test "pointer_to_array_literals" {
    run_test "tests/pointer_to_array_literals"
}

@test "pointer_to_array_literals_goroutines" {
    run_test "tests/pointer_to_array_literals_goroutines"
}

@test "pointer_to_map" {
    run_test "tests/pointer_to_map"
}

@test "pointer_to_map_goroutines" {
    run_test "tests/pointer_to_map_goroutines"
}

@test "pointer_to_pointer_receiver_field" {
    run_test "tests/pointer_to_pointer_receiver_field"
}

@test "pointer_to_pointer_slots" {
    run_test "tests/pointer_to_pointer_slots"
}

@test "pointer_to_pointer_slots_goroutines" {
    run_test "tests/pointer_to_pointer_slots_goroutines"
}

@test "pointers_basic" {
    run_test "tests/pointers_basic"
}

@test "pointers_converted_to_interfaces_of_importing_packages" {
    run_test "tests/pointers_converted_to_interfaces_of_importing_packages"
}

@test "pointers_converted_to_interfaces_of_importing_packages_goroutines" {
    run_test "tests/pointers_converted_to_interfaces_of_importing_packages_goroutines"
}

@test "pointers_dereference" {
    run_test "tests/pointers_dereference"
}

@test "pointers_simple" {
    run_test "tests/pointers_simple"
}

@test "pointers_to_scalars_in_interfaces" {
    run_test "tests/pointers_to_scalars_in_interfaces"
}

@test "pointers_to_scalars_in_interfaces_goroutines" {
    run_test "tests/pointers_to_scalars_in_interfaces_goroutines"
}

@test "pointers_to_slice_literals" {
    run_test "tests/pointers_to_slice_literals"
}

@test "pointers_to_slice_literals_goroutines" {
    run_test "tests/pointers_to_slice_literals_goroutines"
}

@test "pointers_with_value_methods_in_interfaces" {
    run_test "tests/pointers_with_value_methods_in_interfaces"
}

@test "pointers_with_value_methods_in_interfaces_goroutines" {
    run_test "tests/pointers_with_value_methods_in_interfaces_goroutines"
}

@test "positional_struct_nil_slice_field" {
    run_test "tests/positional_struct_nil_slice_field"
}

@test "print_boxed_bool_key_map_and_integers" {
    run_test "tests/print_boxed_bool_key_map_and_integers"
}

@test "print_boxed_composite_values" {
    run_test "tests/print_boxed_composite_values"
}

@test "print_float_exponent_forms" {
    run_test "tests/print_float_exponent_forms"
}

@test "print_float_exponent_forms_goroutines" {
    run_test "tests/print_float_exponent_forms_goroutines"
}

@test "print_interface_strings_and_nil_slices" {
    run_test "tests/print_interface_strings_and_nil_slices"
}

@test "print_interface_strings_and_nil_slices_goroutines" {
    run_test "tests/print_interface_strings_and_nil_slices_goroutines"
}

@test "print_interface_value_twice_goroutines" {
    run_test "tests/print_interface_value_twice_goroutines"
}

@test "print_map_fields" {
    run_test "tests/print_map_fields"
}

@test "print_map_fields_goroutines" {
    run_test "tests/print_map_fields_goroutines"
}

@test "print_nested_maps" {
    run_test "tests/print_nested_maps"
}

@test "print_nested_maps_goroutines" {
    run_test "tests/print_nested_maps_goroutines"
}

@test "print_nested_slice" {
    run_test "tests/print_nested_slice"
}

@test "print_nested_slice_goroutines" {
    run_test "tests/print_nested_slice_goroutines"
}

@test "print_nil_error_and_pointer" {
    run_test "tests/print_nil_error_and_pointer"
}

@test "print_nil_error_and_pointer_goroutines" {
    run_test "tests/print_nil_error_and_pointer_goroutines"
}

@test "print_nil_interface_value" {
    run_test "tests/print_nil_interface_value"
}

@test "print_nil_interface_value_goroutines" {
    run_test "tests/print_nil_interface_value_goroutines"
}

@test "print_operands_read_after_calls" {
    run_test "tests/print_operands_read_after_calls"
}

@test "print_operands_read_after_calls_goroutines" {
    run_test "tests/print_operands_read_after_calls_goroutines"
}

@test "print_self_referencing_value_goroutines" {
    run_test "tests/print_self_referencing_value_goroutines"
}

@test "print_spacing_of_interface_operands" {
    run_test "tests/print_spacing_of_interface_operands"
}

@test "print_spacing_of_interface_operands_goroutines" {
    run_test "tests/print_spacing_of_interface_operands_goroutines"
}

@test "printf_args_lock_one_value_goroutines" {
    run_test "tests/printf_args_lock_one_value_goroutines"
}

@test "printf_argument_indexes_through_wrappers" {
    run_test "tests/printf_argument_indexes_through_wrappers"
}

@test "printf_array_element_verbs" {
    run_test "tests/printf_array_element_verbs"
}

@test "printf_basic_slice_verbs" {
    run_test "tests/printf_basic_slice_verbs"
}

@test "printf_basic_slice_verbs_goroutines" {
    run_test "tests/printf_basic_slice_verbs_goroutines"
}

@test "printf_explicit_argument_indexes" {
    run_test "tests/printf_explicit_argument_indexes"
}

@test "printf_go_syntax_verb" {
    run_test "tests/printf_go_syntax_verb"
}

@test "printf_go_syntax_verb_goroutines" {
    run_test "tests/printf_go_syntax_verb_goroutines"
}

@test "printf_literal_format_arg_counts" {
    run_test "tests/printf_literal_format_arg_counts"
}

@test "printf_literal_format_arg_counts_goroutines" {
    run_test "tests/printf_literal_format_arg_counts_goroutines"
}

@test "printf_local_interface_values" {
    run_test "tests/printf_local_interface_values"
}

@test "printf_local_interface_values_goroutines" {
    run_test "tests/printf_local_interface_values_goroutines"
}

@test "printf_map_of_maps" {
    run_test "tests/printf_map_of_maps"
}

@test "printf_nil_interface_arguments" {
    run_test "tests/printf_nil_interface_arguments"
}

@test "printf_nil_interface_arguments_goroutines" {
    run_test "tests/printf_nil_interface_arguments_goroutines"
}

@test "printf_p_verb_receiver" {
    run_test "tests/printf_p_verb_receiver"
}

@test "printf_plus_v_field_names" {
    run_test "tests/printf_plus_v_field_names"
}

@test "printf_plus_v_field_names_goroutines" {
    run_test "tests/printf_plus_v_field_names_goroutines"
}

@test "printf_runtime_format" {
    run_test "tests/printf_runtime_format"
}

@test "printf_runtime_format_goroutines" {
    run_test "tests/printf_runtime_format_goroutines"
}

@test "printf_runtime_format_table" {
    run_test "tests/printf_runtime_format_table"
}

@test "printf_s_byte_slice" {
    run_test "tests/printf_s_byte_slice"
}

@test "printf_v_of_floats" {
    run_test "tests/printf_v_of_floats"
}

@test "printf_verbs_and_literal_method_values" {
    run_test "tests/printf_verbs_and_literal_method_values"
}

@test "printf_verbs_without_a_rust_equivalent" {
    run_test "tests/printf_verbs_without_a_rust_equivalent"
}

@test "printf_verbs_without_a_rust_equivalent_goroutines" {
    run_test "tests/printf_verbs_without_a_rust_equivalent_goroutines"
}

@test "printf_width_decimal" {
    run_test "tests/printf_width_decimal"
}

@test "promoted_fields_read_in_one_expression" {
    run_test "tests/promoted_fields_read_in_one_expression"
}

@test "promoted_fields_read_in_one_expression_goroutines" {
    run_test "tests/promoted_fields_read_in_one_expression_goroutines"
}

@test "promoted_interface_methods" {
    run_test "tests/promoted_interface_methods"
}

@test "promoted_interface_nested_comparison" {
    run_test "tests/promoted_interface_nested_comparison"
}

@test "promoted_method_waits_with_embedded_free" {
    run_test "tests/promoted_method_waits_with_embedded_free"
}

@test "promoted_methods_that_lock_mutexes" {
    run_test "tests/promoted_methods_that_lock_mutexes"
}

@test "promoted_methods_that_lock_mutexes_goroutines" {
    run_test "tests/promoted_methods_that_lock_mutexes_goroutines"
}

@test "promoted_mutating_methods_called_by_outer_methods" {
    run_test "tests/promoted_mutating_methods_called_by_outer_methods"
}

@test "promoted_mutating_methods_called_by_outer_methods_goroutines" {
    run_test "tests/promoted_mutating_methods_called_by_outer_methods_goroutines"
}

@test "promoted_pointer_index_field_assign" {
    run_test "tests/promoted_pointer_index_field_assign"
}

@test "promoted_pointer_map_field_range" {
    run_test "tests/promoted_pointer_map_field_range"
}

@test "promoted_pointer_method_mutates_receiver" {
    run_test "tests/promoted_pointer_method_mutates_receiver"
}

@test "promoted_pointer_method_mutates_receiver_goroutines" {
    run_test "tests/promoted_pointer_method_mutates_receiver_goroutines"
}

@test "promoted_pointer_method_through_interface" {
    run_test "tests/promoted_pointer_method_through_interface"
}

@test "query_builder_and_any_arguments" {
    run_test "tests/query_builder_and_any_arguments"
}

@test "query_builder_and_any_arguments_goroutines" {
    run_test "tests/query_builder_and_any_arguments_goroutines"
}

@test "rand_n_of_defined_integer_types" {
    run_test "tests/rand_n_of_defined_integer_types"
}

@test "rand_n_of_defined_integer_types_goroutines" {
    run_test "tests/rand_n_of_defined_integer_types_goroutines"
}

@test "random_numbers" {
    run_test "tests/random_numbers"
}

@test "range_any_slice_consumed" {
    run_test "tests/range_any_slice_consumed"
}

@test "range_any_slice_materialize" {
    run_test "tests/range_any_slice_materialize"
}

@test "range_array_values_written" {
    run_test "tests/range_array_values_written"
}

@test "range_array_values_written_goroutines" {
    run_test "tests/range_array_values_written_goroutines"
}

@test "range_bound_borrow_released" {
    run_test "tests/range_bound_borrow_released"
}

@test "range_bound_borrow_released_goroutines" {
    run_test "tests/range_bound_borrow_released_goroutines"
}

@test "range_copy_pointer_method_and_struct_type_name" {
    run_test "tests/range_copy_pointer_method_and_struct_type_name"
}

@test "range_defined_float_call_argument" {
    run_test "tests/range_defined_float_call_argument"
}

@test "range_defined_float_call_argument_goroutines" {
    run_test "tests/range_defined_float_call_argument_goroutines"
}

@test "range_index_array_literal" {
    run_test "tests/range_index_array_literal"
}

@test "range_index_assignment" {
    run_test "tests/range_index_assignment"
}

@test "range_index_call_argument" {
    run_test "tests/range_index_call_argument"
}

@test "range_index_conversion_map_key" {
    run_test "tests/range_index_conversion_map_key"
}

@test "range_index_int_comparison" {
    run_test "tests/range_index_int_comparison"
}

@test "range_index_less_than_comparison" {
    run_test "tests/range_index_less_than_comparison"
}

@test "range_index_less_than_comparison_goroutines" {
    run_test "tests/range_index_less_than_comparison_goroutines"
}

@test "range_index_map_int_value" {
    run_test "tests/range_index_map_int_value"
}

@test "range_index_shift_and_negation" {
    run_test "tests/range_index_shift_and_negation"
}

@test "range_index_shift_and_negation_goroutines" {
    run_test "tests/range_index_shift_and_negation_goroutines"
}

@test "range_index_slice_assignment" {
    run_test "tests/range_index_slice_assignment"
}

@test "range_indexes_used_as_ints" {
    run_test "tests/range_indexes_used_as_ints"
}

@test "range_indexes_used_as_ints_goroutines" {
    run_test "tests/range_indexes_used_as_ints_goroutines"
}

@test "range_iteration" {
    run_test "tests/range_iteration"
}

@test "range_loop_assign_to_slice" {
    run_test "tests/range_loop_assign_to_slice"
}

@test "range_loops" {
    run_test "tests/range_loops"
}

@test "range_map_slice_value" {
    run_test "tests/range_map_slice_value"
}

@test "range_nested_map_lookup_keys" {
    run_test "tests/range_nested_map_lookup_keys"
}

@test "range_nil_map_parameter" {
    run_test "tests/range_nil_map_parameter"
}

@test "range_nil_named_map_field" {
    run_test "tests/range_nil_named_map_field"
}

@test "range_over_any_slice_values" {
    run_test "tests/range_over_any_slice_values"
}

@test "range_over_any_slice_values_goroutines" {
    run_test "tests/range_over_any_slice_values_goroutines"
}

@test "range_over_error_channels" {
    run_test "tests/range_over_error_channels"
}

@test "range_over_func" {
    run_test "tests/range_over_func"
}

@test "range_over_func_defers" {
    run_test "tests/range_over_func_defers"
}

@test "range_over_func_defers_goroutines" {
    run_test "tests/range_over_func_defers_goroutines"
}

@test "range_over_func_goroutines" {
    run_test "tests/range_over_func_goroutines"
}

@test "range_over_func_nested_and_labeled" {
    run_test "tests/range_over_func_nested_and_labeled"
}

@test "range_over_func_nested_and_labeled_goroutines" {
    run_test "tests/range_over_func_nested_and_labeled_goroutines"
}

@test "range_over_func_results_and_bindings" {
    run_test "tests/range_over_func_results_and_bindings"
}

@test "range_over_int_types" {
    run_test "tests/range_over_int_types"
}

@test "range_over_integer" {
    run_test "tests/range_over_integer"
}

@test "range_over_literals_that_read_variables" {
    run_test "tests/range_over_literals_that_read_variables"
}

@test "range_over_literals_that_read_variables_goroutines" {
    run_test "tests/range_over_literals_that_read_variables_goroutines"
}

@test "range_over_slice_bounds" {
    run_test "tests/range_over_slice_bounds"
}

@test "range_over_slice_field" {
    run_test "tests/range_over_slice_field"
}

@test "range_pointer_fields" {
    run_test "tests/range_pointer_fields"
}

@test "range_pointer_return" {
    run_test "tests/range_pointer_return"
}

@test "range_pointer_value_reassign" {
    run_test "tests/range_pointer_value_reassign"
}

@test "range_reference_short_decl" {
    run_test "tests/range_reference_short_decl"
}

@test "range_return_struct_value" {
    run_test "tests/range_return_struct_value"
}

@test "range_rows_write_through_to_the_grid" {
    run_test "tests/range_rows_write_through_to_the_grid"
}

@test "range_rows_write_through_to_the_grid_goroutines" {
    run_test "tests/range_rows_write_through_to_the_grid_goroutines"
}

@test "range_rune_arithmetic" {
    run_test "tests/range_rune_arithmetic"
}

@test "range_rune_arithmetic_goroutines" {
    run_test "tests/range_rune_arithmetic_goroutines"
}

@test "range_rune_print" {
    run_test "tests/range_rune_print"
}

@test "range_selector_string_values" {
    run_test "tests/range_selector_string_values"
}

@test "range_slice_value_reassigned" {
    run_test "tests/range_slice_value_reassigned"
}

@test "range_slice_values_passed_to_stdlib" {
    run_test "tests/range_slice_values_passed_to_stdlib"
}

@test "range_slice_values_passed_to_stdlib_goroutines" {
    run_test "tests/range_slice_values_passed_to_stdlib_goroutines"
}

@test "range_stdlib_interface_map_value" {
    run_test "tests/range_stdlib_interface_map_value"
}

@test "range_stdlib_interface_slice_call" {
    run_test "tests/range_stdlib_interface_slice_call"
}

@test "range_string_closure_capture" {
    run_test "tests/range_string_closure_capture"
}

@test "range_string_key_slice_literal_reuse" {
    run_test "tests/range_string_key_slice_literal_reuse"
}

@test "range_string_method_argument" {
    run_test "tests/range_string_method_argument"
}

@test "range_string_range_variable" {
    run_test "tests/range_string_range_variable"
}

@test "range_string_range_variable_goroutines" {
    run_test "tests/range_string_range_variable_goroutines"
}

@test "range_string_rune_call_switch" {
    run_test "tests/range_string_rune_call_switch"
}

@test "range_string_switch" {
    run_test "tests/range_string_switch"
}

@test "range_string_value_reassign" {
    run_test "tests/range_string_value_reassign"
}

@test "range_string_values" {
    run_test "tests/range_string_values"
}

@test "range_string_values_goroutines" {
    run_test "tests/range_string_values_goroutines"
}

@test "range_strings_appended_to_in_their_bodies" {
    run_test "tests/range_strings_appended_to_in_their_bodies"
}

@test "range_strings_appended_to_in_their_bodies_goroutines" {
    run_test "tests/range_strings_appended_to_in_their_bodies_goroutines"
}

@test "range_values_in_interfaces" {
    run_test "tests/range_values_in_interfaces"
}

@test "range_values_in_interfaces_goroutines" {
    run_test "tests/range_values_in_interfaces_goroutines"
}

@test "range_values_kept_while_the_slice_changes" {
    run_test "tests/range_values_kept_while_the_slice_changes"
}

@test "range_values_kept_while_the_slice_changes_goroutines" {
    run_test "tests/range_values_kept_while_the_slice_changes_goroutines"
}

@test "range_values_redeclared_and_addressed" {
    run_test "tests/range_values_redeclared_and_addressed"
}

@test "range_values_redeclared_and_addressed_goroutines" {
    run_test "tests/range_values_redeclared_and_addressed_goroutines"
}

@test "range_variable_in_interface" {
    run_test "tests/range_variable_in_interface"
}

@test "range_variable_in_interface_goroutines" {
    run_test "tests/range_variable_in_interface_goroutines"
}

@test "range_variables_redeclared_in_their_bodies" {
    run_test "tests/range_variables_redeclared_in_their_bodies"
}

@test "range_variables_redeclared_in_their_bodies_goroutines" {
    run_test "tests/range_variables_redeclared_in_their_bodies_goroutines"
}

@test "range_variables_shadowed_by_closure_parameters" {
    run_test "tests/range_variables_shadowed_by_closure_parameters"
}

@test "range_variables_shadowed_by_closure_parameters_goroutines" {
    run_test "tests/range_variables_shadowed_by_closure_parameters_goroutines"
}

@test "range_vars_boxed_as_go_types" {
    run_test "tests/range_vars_boxed_as_go_types"
}

@test "range_wrapped_call_and_array_pointer" {
    run_test "tests/range_wrapped_call_and_array_pointer"
}

@test "range_wrapped_ptr_to_any_field" {
    run_test "tests/range_wrapped_ptr_to_any_field"
}

@test "rate_limiting" {
    run_test "tests/rate_limiting"
}

@test "raw_string_literals" {
    run_test "tests/raw_string_literals"
}

@test "realistic_big_numbers_heap_time_binary" {
    run_test "tests/realistic_big_numbers_heap_time_binary"
}

@test "realistic_closures_and_control_flow" {
    run_test "tests/realistic_closures_and_control_flow"
}

@test "realistic_concurrent_bank" {
    run_test "tests/realistic_concurrent_bank"
}

@test "realistic_concurrent_crawler" {
    run_test "tests/realistic_concurrent_crawler"
}

@test "realistic_content_addressed_store" {
    run_test "tests/realistic_content_addressed_store"
}

@test "realistic_context_pipeline" {
    run_test "tests/realistic_context_pipeline"
}

@test "realistic_csv_report_tabwriter" {
    run_test "tests/realistic_csv_report_tabwriter"
}

@test "realistic_event_bus_packages" {
    run_test "tests/realistic_event_bus_packages"
}

@test "realistic_expression_calculator" {
    run_test "tests/realistic_expression_calculator"
}

@test "realistic_flags_lists_and_builders" {
    run_test "tests/realistic_flags_lists_and_builders"
}

@test "realistic_flags_scan_and_math" {
    run_test "tests/realistic_flags_scan_and_math"
}

@test "realistic_generic_collections" {
    run_test "tests/realistic_generic_collections"
}

@test "realistic_generic_iterators_pull_and_trees" {
    run_test "tests/realistic_generic_iterators_pull_and_trees"
}

@test "realistic_generic_tree_and_groups" {
    run_test "tests/realistic_generic_tree_and_groups"
}

@test "realistic_generic_tree_and_shapes" {
    run_test "tests/realistic_generic_tree_and_shapes"
}

@test "realistic_generics_errors_and_shapes" {
    run_test "tests/realistic_generics_errors_and_shapes"
}

@test "realistic_generics_iterators_and_sets" {
    run_test "tests/realistic_generics_iterators_and_sets"
}

@test "realistic_ini_config_report" {
    run_test "tests/realistic_ini_config_report"
}

@test "realistic_json_parser" {
    run_test "tests/realistic_json_parser"
}

@test "realistic_ledger_with_recover" {
    run_test "tests/realistic_ledger_with_recover"
}

@test "realistic_library_loans" {
    run_test "tests/realistic_library_loans"
}

@test "realistic_life_flags_and_numbers" {
    run_test "tests/realistic_life_flags_and_numbers"
}

@test "realistic_lisp_interpreter" {
    run_test "tests/realistic_lisp_interpreter"
}

@test "realistic_lru_errors_and_states" {
    run_test "tests/realistic_lru_errors_and_states"
}

@test "realistic_markdown_outline" {
    run_test "tests/realistic_markdown_outline"
}

@test "realistic_matrix_and_payroll" {
    run_test "tests/realistic_matrix_and_payroll"
}

@test "realistic_middleware_router" {
    run_test "tests/realistic_middleware_router"
}

@test "realistic_options_and_decorators" {
    run_test "tests/realistic_options_and_decorators"
}

@test "realistic_pipeline_cache_and_workers" {
    run_test "tests/realistic_pipeline_cache_and_workers"
}

@test "realistic_precedence_parser_recovering_syntax_errors" {
    run_test "tests/realistic_precedence_parser_recovering_syntax_errors"
}

@test "realistic_router_middleware" {
    run_test "tests/realistic_router_middleware"
}

@test "realistic_service_embedding" {
    run_test "tests/realistic_service_embedding"
}

@test "realistic_shapes_and_values" {
    run_test "tests/realistic_shapes_and_values"
}

@test "realistic_shapes_store_and_words" {
    run_test "tests/realistic_shapes_store_and_words"
}

@test "realistic_task_scheduler_heap" {
    run_test "tests/realistic_task_scheduler_heap"
}

@test "realistic_text_adventure" {
    run_test "tests/realistic_text_adventure"
}

@test "realistic_time_schedule" {
    run_test "tests/realistic_time_schedule"
}

@test "realistic_toy_rsa" {
    run_test "tests/realistic_toy_rsa"
}

@test "realistic_values_trees_and_embedding" {
    run_test "tests/realistic_values_trees_and_embedding"
}

@test "realistic_worker_pool_fan_in_and_rwmutex" {
    run_test "tests/realistic_worker_pool_fan_in_and_rwmutex"
}

@test "realistic_worker_pool_pipeline" {
    run_test "tests/realistic_worker_pool_pipeline"
}

@test "rebox_asserted_slice" {
    run_test "tests/rebox_asserted_slice"
}

@test "receive_assignments" {
    run_test "tests/receive_assignments"
}

@test "receive_assignments_goroutines" {
    run_test "tests/receive_assignments_goroutines"
}

@test "received_strings_passed_to_stdlib" {
    run_test "tests/received_strings_passed_to_stdlib"
}

@test "received_strings_passed_to_stdlib_goroutines" {
    run_test "tests/received_strings_passed_to_stdlib_goroutines"
}

@test "receiver_basic_field_argument_value" {
    run_test "tests/receiver_basic_field_argument_value"
}

@test "receiver_field_argument_snapshot" {
    run_test "tests/receiver_field_argument_snapshot"
}

@test "receiver_field_boxed_in_interface" {
    run_test "tests/receiver_field_boxed_in_interface"
}

@test "receiver_field_boxed_in_interface_goroutines" {
    run_test "tests/receiver_field_boxed_in_interface_goroutines"
}

@test "receiver_pointer_field_literal" {
    run_test "tests/receiver_pointer_field_literal"
}

@test "receiver_pointer_identity" {
    run_test "tests/receiver_pointer_identity"
}

@test "receiver_pointer_identity_goroutines" {
    run_test "tests/receiver_pointer_identity_goroutines"
}

@test "receiver_self_argument_temps" {
    run_test "tests/receiver_self_argument_temps"
}

@test "receivers_assigned_from_call_results" {
    run_test "tests/receivers_assigned_from_call_results"
}

@test "receivers_assigned_from_call_results_goroutines" {
    run_test "tests/receivers_assigned_from_call_results_goroutines"
}

@test "receivers_of_defined_slices_and_maps_returned" {
    run_test "tests/receivers_of_defined_slices_and_maps_returned"
}

@test "receivers_of_defined_slices_and_maps_returned_goroutines" {
    run_test "tests/receivers_of_defined_slices_and_maps_returned_goroutines"
}

@test "recover_named_type_assertion" {
    run_test "tests/recover_named_type_assertion"
}

@test "recover_nil_pointer_runtime_error" {
    run_test "tests/recover_nil_pointer_runtime_error"
}

@test "recover_nil_pointer_runtime_error_goroutines" {
    run_test "tests/recover_nil_pointer_runtime_error_goroutines"
}

@test "recover_runtime_error_values" {
    run_test "tests/recover_runtime_error_values"
}

@test "recover_runtime_error_values_goroutines" {
    run_test "tests/recover_runtime_error_values_goroutines"
}

@test "recover_without_goroutines" {
    run_test "tests/recover_without_goroutines"
}

@test "recover_without_goroutines_goroutines" {
    run_test "tests/recover_without_goroutines_goroutines"
}

@test "recovered_type_assertion_failures_are_errors" {
    run_test "tests/recovered_type_assertion_failures_are_errors"
}

@test "recovered_type_assertion_failures_are_errors_goroutines" {
    run_test "tests/recovered_type_assertion_failures_are_errors_goroutines"
}

@test "recursion_basic" {
    run_test "tests/recursion_basic"
}

@test "recursion_factorial" {
    run_test "tests/recursion_factorial"
}

@test "recursive_closure_assignment" {
    run_test "tests/recursive_closure_assignment"
}

@test "reflect_string_header_from_string" {
    run_test "tests/reflect_string_header_from_string"
}

@test "reflect_string_header_pointer" {
    run_test "tests/reflect_string_header_pointer"
}

@test "reflect_string_header_struct_literal" {
    run_test "tests/reflect_string_header_struct_literal"
}

@test "reflect_structtag_conversion" {
    run_test "tests/reflect_structtag_conversion"
}

@test "reflect_type_names" {
    run_test "tests/reflect_type_names"
}

@test "reflect_type_names_goroutines" {
    run_test "tests/reflect_type_names_goroutines"
}

@test "reflect_typeof_non_struct" {
    run_test "tests/reflect_typeof_non_struct"
}

@test "reflect_valueof_struct_bool_fields" {
    run_test "tests/reflect_valueof_struct_bool_fields"
}

@test "regex_basic" {
    run_test "tests/regex_basic"
}

@test "regexp_alternation_literals" {
    run_test "tests/regexp_alternation_literals"
}

@test "regexp_from_source" {
    run_test "tests/regexp_from_source"
}

@test "regexp_from_source_goroutines" {
    run_test "tests/regexp_from_source_goroutines"
}

@test "regexp_methods" {
    run_test "tests/regexp_methods"
}

@test "regexp_templates_and_flags" {
    run_test "tests/regexp_templates_and_flags"
}

@test "renamed_sync_import" {
    run_test "tests/renamed_sync_import"
}

@test "return_conversion_as_interface" {
    run_test "tests/return_conversion_as_interface"
}

@test "return_forwards_results_into_interfaces" {
    run_test "tests/return_forwards_results_into_interfaces"
}

@test "return_forwards_results_into_interfaces_goroutines" {
    run_test "tests/return_forwards_results_into_interfaces_goroutines"
}

@test "return_indexed_pointer" {
    run_test "tests/return_indexed_pointer"
}

@test "return_pointer_selector_field" {
    run_test "tests/return_pointer_selector_field"
}

@test "return_selector_values" {
    run_test "tests/return_selector_values"
}

@test "return_slice_literal" {
    run_test "tests/return_slice_literal"
}

@test "return_string_const" {
    run_test "tests/return_string_const"
}

@test "rune_constants_of_other_types" {
    run_test "tests/rune_constants_of_other_types"
}

@test "rune_constants_of_other_types_goroutines" {
    run_test "tests/rune_constants_of_other_types_goroutines"
}

@test "rune_escape_literals" {
    run_test "tests/rune_escape_literals"
}

@test "rune_literal_escapes" {
    run_test "tests/rune_literal_escapes"
}

@test "rune_literals_in_byte_fields" {
    run_test "tests/rune_literals_in_byte_fields"
}

@test "rune_literals_in_byte_fields_goroutines" {
    run_test "tests/rune_literals_in_byte_fields_goroutines"
}

@test "rune_map_keys_from_string_range" {
    run_test "tests/rune_map_keys_from_string_range"
}

@test "rune_map_keys_from_string_range_goroutines" {
    run_test "tests/rune_map_keys_from_string_range_goroutines"
}

@test "runtime_error_assertions" {
    run_test "tests/runtime_error_assertions"
}

@test "runtime_error_assertions_goroutines" {
    run_test "tests/runtime_error_assertions_goroutines"
}

@test "runtime_errors_recovered_as_error_values" {
    run_test "tests/runtime_errors_recovered_as_error_values"
}

@test "runtime_format_structs_and_arrays" {
    run_test "tests/runtime_format_structs_and_arrays"
}

@test "runtime_format_structs_and_arrays_goroutines" {
    run_test "tests/runtime_format_structs_and_arrays_goroutines"
}

@test "runtime_format_with_package_level_names" {
    run_test "tests/runtime_format_with_package_level_names"
}

@test "runtime_format_with_package_level_names_goroutines" {
    run_test "tests/runtime_format_with_package_level_names_goroutines"
}

@test "runtime_gomaxprocs" {
    run_test "tests/runtime_gomaxprocs"
}

@test "runtime_scheduler_calls" {
    run_test "tests/runtime_scheduler_calls"
}

@test "runtime_set_finalizer" {
    run_test "tests/runtime_set_finalizer"
}

@test "rust_keyword_identifiers" {
    run_test "tests/rust_keyword_identifiers"
}

@test "rwmutex_many_readers_and_writers_goroutines" {
    run_test "tests/rwmutex_many_readers_and_writers_goroutines"
}

@test "rwmutex_methods_through_pointer_expressions" {
    run_test "tests/rwmutex_methods_through_pointer_expressions"
}

@test "scalar_pointer_text_printed_directly" {
    run_test "tests/scalar_pointer_text_printed_directly"
}

@test "scalar_pointer_text_printed_directly_goroutines" {
    run_test "tests/scalar_pointer_text_printed_directly_goroutines"
}

@test "scalar_return_unwrapped" {
    run_test "tests/scalar_return_unwrapped"
}

@test "select_basic" {
    run_test "tests/select_basic"
}

@test "select_closed_channel_labeled_break" {
    run_test "tests/select_closed_channel_labeled_break"
}

@test "select_default_written_before_cases" {
    run_test "tests/select_default_written_before_cases"
}

@test "select_operands_once" {
    run_test "tests/select_operands_once"
}

@test "select_receives_of_pointers" {
    run_test "tests/select_receives_of_pointers"
}

@test "select_receives_of_pointers_goroutines" {
    run_test "tests/select_receives_of_pointers_goroutines"
}

@test "select_statements" {
    run_test "tests/select_statements"
}

@test "select_with_source_stdlib" {
    run_test "tests/select_with_source_stdlib"
}

@test "selector_chain_back_pointers" {
    run_test "tests/selector_chain_back_pointers"
}

@test "selector_chain_back_pointers_goroutines" {
    run_test "tests/selector_chain_back_pointers_goroutines"
}

@test "selector_map_field_short_decl_range" {
    run_test "tests/selector_map_field_short_decl_range"
}

@test "selector_nil_comparison_drops_owner_lock" {
    run_test "tests/selector_nil_comparison_drops_owner_lock"
}

@test "selector_slice_call_argument" {
    run_test "tests/selector_slice_call_argument"
}

@test "selector_slice_short_decl_capture" {
    run_test "tests/selector_slice_short_decl_capture"
}

@test "selector_string_clone" {
    run_test "tests/selector_string_clone"
}

@test "selector_string_struct_literal_field" {
    run_test "tests/selector_string_struct_literal_field"
}

@test "selector_struct_field_copy" {
    run_test "tests/selector_struct_field_copy"
}

@test "selects_send_to_selects" {
    run_test "tests/selects_send_to_selects"
}

@test "shadowed_range_var_field_assign" {
    run_test "tests/shadowed_range_var_field_assign"
}

@test "shared_mutation" {
    run_test "tests/shared_mutation"
}

@test "shared_stdlib_stubs_external" {
    run_test "tests/shared_stdlib_stubs_external"
}

@test "shift_count_semantics" {
    run_test "tests/shift_count_semantics"
}

@test "shift_count_semantics_goroutines" {
    run_test "tests/shift_count_semantics_goroutines"
}

@test "signed_division_wraps" {
    run_test "tests/signed_division_wraps"
}

@test "simple_embedding" {
    run_test "tests/simple_embedding"
}

@test "simple_functions" {
    run_test "tests/simple_functions"
}

@test "simple_multiple_returns" {
    run_test "tests/simple_multiple_returns"
}

@test "simple_range" {
    run_test "tests/simple_range"
}

@test "slice_argument_is_a_header_copy" {
    run_test "tests/slice_argument_is_a_header_copy"
}

@test "slice_elem_linked_list" {
    run_test "tests/slice_elem_linked_list"
}

@test "slice_elem_linked_list_goroutines" {
    run_test "tests/slice_elem_linked_list_goroutines"
}

@test "slice_elem_pointer_append" {
    run_test "tests/slice_elem_pointer_append"
}

@test "slice_elem_pointer_held_edges" {
    run_test "tests/slice_elem_pointer_held_edges"
}

@test "slice_elem_pointer_index_out_of_range" {
    run_test "tests/slice_elem_pointer_index_out_of_range"
}

@test "slice_elem_pointer_index_out_of_range_goroutines" {
    run_test "tests/slice_elem_pointer_index_out_of_range_goroutines"
}

@test "slice_elem_pointer_local_struct" {
    run_test "tests/slice_elem_pointer_local_struct"
}

@test "slice_elem_pointer_map" {
    run_test "tests/slice_elem_pointer_map"
}

@test "slice_elem_pointer_short_decl" {
    run_test "tests/slice_elem_pointer_short_decl"
}

@test "slice_elem_ptr_backing_array" {
    run_test "tests/slice_elem_ptr_backing_array"
}

@test "slice_elem_ptr_backing_array_goroutines" {
    run_test "tests/slice_elem_ptr_backing_array_goroutines"
}

@test "slice_elem_struct_ptr_index" {
    run_test "tests/slice_elem_struct_ptr_index"
}

@test "slice_elem_struct_ptr_index_goroutines" {
    run_test "tests/slice_elem_struct_ptr_index_goroutines"
}

@test "slice_element_pointer_field_receiver" {
    run_test "tests/slice_element_pointer_field_receiver"
}

@test "slice_element_pointer_identity" {
    run_test "tests/slice_element_pointer_identity"
}

@test "slice_element_pointer_identity_goroutines" {
    run_test "tests/slice_element_pointer_identity_goroutines"
}

@test "slice_element_pointer_keys" {
    run_test "tests/slice_element_pointer_keys"
}

@test "slice_element_pointer_keys_goroutines" {
    run_test "tests/slice_element_pointer_keys_goroutines"
}

@test "slice_element_pointer_methods" {
    run_test "tests/slice_element_pointer_methods"
}

@test "slice_element_pointer_methods_goroutines" {
    run_test "tests/slice_element_pointer_methods_goroutines"
}

@test "slice_element_pointers_converted_to_their_type" {
    run_test "tests/slice_element_pointers_converted_to_their_type"
}

@test "slice_element_pointers_converted_to_their_type_goroutines" {
    run_test "tests/slice_element_pointers_converted_to_their_type_goroutines"
}

@test "slice_element_pointers_in_maps_and_channels" {
    run_test "tests/slice_element_pointers_in_maps_and_channels"
}

@test "slice_element_pointers_in_maps_and_channels_goroutines" {
    run_test "tests/slice_element_pointers_in_maps_and_channels_goroutines"
}

@test "slice_expr_call_argument" {
    run_test "tests/slice_expr_call_argument"
}

@test "slice_expr_into_raw_element_slot" {
    run_test "tests/slice_expr_into_raw_element_slot"
}

@test "slice_expr_method_argument" {
    run_test "tests/slice_expr_method_argument"
}

@test "slice_field_range_reentrant_method" {
    run_test "tests/slice_field_range_reentrant_method"
}

@test "slice_fields_assigned_from_slices_of_slices" {
    run_test "tests/slice_fields_assigned_from_slices_of_slices"
}

@test "slice_headers_copy_and_share" {
    run_test "tests/slice_headers_copy_and_share"
}

@test "slice_literal_nil_slice_element" {
    run_test "tests/slice_literal_nil_slice_element"
}

@test "slice_of_maps_type_param_dependency" {
    run_test "tests/slice_of_maps_type_param_dependency"
}

@test "slice_operations_advanced" {
    run_test "tests/slice_operations_advanced"
}

@test "slice_parallel_swap" {
    run_test "tests/slice_parallel_swap"
}

@test "slice_pointer_dereference_prints" {
    run_test "tests/slice_pointer_dereference_prints"
}

@test "slice_pointer_dereference_prints_goroutines" {
    run_test "tests/slice_pointer_dereference_prints_goroutines"
}

@test "slice_pointer_panic_recover" {
    run_test "tests/slice_pointer_panic_recover"
}

@test "slice_pointer_reentrant_access" {
    run_test "tests/slice_pointer_reentrant_access"
}

@test "slice_pointer_variable_literal" {
    run_test "tests/slice_pointer_variable_literal"
}

@test "slice_reslice_within_capacity" {
    run_test "tests/slice_reslice_within_capacity"
}

@test "slice_rows_sorted_through_range_values" {
    run_test "tests/slice_rows_sorted_through_range_values"
}

@test "slice_rows_sorted_through_range_values_goroutines" {
    run_test "tests/slice_rows_sorted_through_range_values_goroutines"
}

@test "slice_shared_with_package_variable_or_element" {
    run_test "tests/slice_shared_with_package_variable_or_element"
}

@test "slice_types_holding_themselves" {
    run_test "tests/slice_types_holding_themselves"
}

@test "slice_types_holding_themselves_goroutines" {
    run_test "tests/slice_types_holding_themselves_goroutines"
}

@test "slices_append" {
    run_test "tests/slices_append"
}

@test "slices_basic" {
    run_test "tests/slices_basic"
}

@test "slices_clip_append" {
    run_test "tests/slices_clip_append"
}

@test "slices_clone_in_another_package" {
    run_test "tests/slices_clone_in_another_package"
}

@test "slices_clone_pointer_slice" {
    run_test "tests/slices_clone_pointer_slice"
}

@test "slices_contains" {
    run_test "tests/slices_contains"
}

@test "slices_delete" {
    run_test "tests/slices_delete"
}

@test "slices_generics_over_slices_of_slices" {
    run_test "tests/slices_generics_over_slices_of_slices"
}

@test "slices_generics_over_slices_of_slices_goroutines" {
    run_test "tests/slices_generics_over_slices_of_slices_goroutines"
}

@test "slices_maps_cmp_from_source" {
    run_test "tests/slices_maps_cmp_from_source"
}

@test "slices_maps_cmp_from_source_goroutines" {
    run_test "tests/slices_maps_cmp_from_source_goroutines"
}

@test "slices_maps_in_another_package" {
    run_test "tests/slices_maps_in_another_package"
}

@test "slices_maps_in_another_package_goroutines" {
    run_test "tests/slices_maps_in_another_package_goroutines"
}

@test "slices_of_defined_slices_from_variables" {
    run_test "tests/slices_of_defined_slices_from_variables"
}

@test "slices_of_defined_slices_from_variables_goroutines" {
    run_test "tests/slices_of_defined_slices_from_variables_goroutines"
}

@test "slices_of_maps_element_writers" {
    run_test "tests/slices_of_maps_element_writers"
}

@test "slices_of_maps_element_writers_goroutines" {
    run_test "tests/slices_of_maps_element_writers_goroutines"
}

@test "slices_of_maps_from_channel_range_and_select" {
    run_test "tests/slices_of_maps_from_channel_range_and_select"
}

@test "slices_of_maps_generic_make_promoted_field_and_send" {
    run_test "tests/slices_of_maps_generic_make_promoted_field_and_send"
}

@test "slices_of_maps_handle_boundaries" {
    run_test "tests/slices_of_maps_handle_boundaries"
}

@test "slices_of_maps_handle_boundaries_goroutines" {
    run_test "tests/slices_of_maps_handle_boundaries_goroutines"
}

@test "slices_of_maps_more_review_cases" {
    run_test "tests/slices_of_maps_more_review_cases"
}

@test "slices_of_maps_more_review_cases_goroutines" {
    run_test "tests/slices_of_maps_more_review_cases_goroutines"
}

@test "slices_of_maps_package_globals_and_named_arrays" {
    run_test "tests/slices_of_maps_package_globals_and_named_arrays"
}

@test "slices_of_maps_review_cases" {
    run_test "tests/slices_of_maps_review_cases"
}

@test "slices_of_maps_review_cases_goroutines" {
    run_test "tests/slices_of_maps_review_cases_goroutines"
}

@test "slices_of_maps_share" {
    run_test "tests/slices_of_maps_share"
}

@test "slices_of_maps_share_goroutines" {
    run_test "tests/slices_of_maps_share_goroutines"
}

@test "slices_of_maps_struct_field_and_clear" {
    run_test "tests/slices_of_maps_struct_field_and_clear"
}

@test "slices_sort_func" {
    run_test "tests/slices_sort_func"
}

@test "sort_and_filepath_call_slices" {
    run_test "tests/sort_and_filepath_call_slices"
}

@test "sort_by_embedded_slice_types" {
    run_test "tests/sort_by_embedded_slice_types"
}

@test "sort_func_interface_param_call" {
    run_test "tests/sort_func_interface_param_call"
}

@test "sort_func_interface_slice" {
    run_test "tests/sort_func_interface_slice"
}

@test "sort_func_pointer_slice" {
    run_test "tests/sort_func_pointer_slice"
}

@test "sort_local_structs_with_any_comparison" {
    run_test "tests/sort_local_structs_with_any_comparison"
}

@test "sort_named_strings" {
    run_test "tests/sort_named_strings"
}

@test "sort_nil_slice" {
    run_test "tests/sort_nil_slice"
}

@test "sort_package_slice_types" {
    run_test "tests/sort_package_slice_types"
}

@test "sort_package_slice_types_goroutines" {
    run_test "tests/sort_package_slice_types_goroutines"
}

@test "sort_reverse_and_search_sorted" {
    run_test "tests/sort_reverse_and_search_sorted"
}

@test "sort_slice" {
    run_test "tests/sort_slice"
}

@test "sort_slice_ties_and_large_inputs" {
    run_test "tests/sort_slice_ties_and_large_inputs"
}

@test "source_context_background" {
    run_test "tests/source_context_background"
}

@test "source_stdlib_bytes_buffer_basic" {
    run_test "tests/source_stdlib_bytes_buffer_basic"
}

@test "source_stdlib_go_ast_manual_decl_cross_package" {
    run_test "tests/source_stdlib_go_ast_manual_decl_cross_package"
}

@test "source_stdlib_go_ast_walk_call_expr" {
    run_test "tests/source_stdlib_go_ast_walk_call_expr"
}

@test "source_stdlib_go_parser_types_check_bridge_arg" {
    run_test "tests/source_stdlib_go_parser_types_check_bridge_arg"
}

@test "source_stdlib_go_token_fileset" {
    run_test "tests/source_stdlib_go_token_fileset"
}

@test "source_stdlib_go_token_lookup" {
    run_test "tests/source_stdlib_go_token_lookup"
}

@test "source_stdlib_go_token_types_bridge_arg" {
    run_test "tests/source_stdlib_go_token_types_bridge_arg"
}

@test "source_stdlib_go_types_check_manual_ast_decl" {
    run_test "tests/source_stdlib_go_types_check_manual_ast_decl"
}

@test "source_stdlib_go_types_checker_files" {
    run_test "tests/source_stdlib_go_types_checker_files"
}

@test "source_stdlib_go_types_new_type_name" {
    run_test "tests/source_stdlib_go_types_new_type_name"
}

@test "source_stdlib_io_copy" {
    run_test "tests/source_stdlib_io_copy"
}

@test "source_stdlib_io_fs_filemode" {
    run_test "tests/source_stdlib_io_fs_filemode"
}

@test "source_stdlib_math_floor_default" {
    run_test "tests/source_stdlib_math_floor_default"
}

@test "source_stdlib_parser_decl_cross_package" {
    run_test "tests/source_stdlib_parser_decl_cross_package"
}

@test "source_stdlib_path_filepath_isabs" {
    run_test "tests/source_stdlib_path_filepath_isabs"
}

@test "source_stdlib_pointer_as_local_interface" {
    run_test "tests/source_stdlib_pointer_as_local_interface"
}

@test "source_stdlib_pointer_as_local_interface_goroutines" {
    run_test "tests/source_stdlib_pointer_as_local_interface_goroutines"
}

@test "source_stdlib_strconv_unquote" {
    run_test "tests/source_stdlib_strconv_unquote"
}

@test "source_stdlib_strings_index_byte" {
    run_test "tests/source_stdlib_strings_index_byte"
}

@test "source_stdlib_sync_map_load" {
    run_test "tests/source_stdlib_sync_map_load"
}

@test "source_stdlib_utf8_rune_count" {
    run_test "tests/source_stdlib_utf8_rune_count"
}

@test "spinning_goroutine_lets_others_run" {
    run_test "tests/spinning_goroutine_lets_others_run"
}

@test "star_pointer_incdec" {
    run_test "tests/star_pointer_incdec"
}

@test "state_function_types" {
    run_test "tests/state_function_types"
}

@test "state_function_types_goroutines" {
    run_test "tests/state_function_types_goroutines"
}

@test "state_machine_closure_table" {
    run_test "tests/state_machine_closure_table"
}

@test "state_machine_closure_table_goroutines" {
    run_test "tests/state_machine_closure_table_goroutines"
}

@test "stateful_goroutines" {
    run_test "tests/stateful_goroutines"
}

@test "statement_reads_what_it_writes" {
    run_test "tests/statement_reads_what_it_writes"
}

@test "statement_reads_what_it_writes_goroutines" {
    run_test "tests/statement_reads_what_it_writes_goroutines"
}

@test "stdlib_concrete_error_variable" {
    run_test "tests/stdlib_concrete_error_variable"
}

@test "stdlib_from_source_smoke" {
    run_test "tests/stdlib_from_source_smoke"
}

@test "stdlib_function_field_stub" {
    run_test "tests/stdlib_function_field_stub"
}

@test "stdlib_function_type_alias" {
    run_test "tests/stdlib_function_type_alias"
}

@test "stdlib_imports" {
    run_test "tests/stdlib_imports"
}

@test "stdlib_indexed_pointer_method" {
    run_test "tests/stdlib_indexed_pointer_method"
}

@test "stdlib_interface_call_argument" {
    run_test "tests/stdlib_interface_call_argument"
}

@test "stdlib_interface_downcast" {
    run_test "tests/stdlib_interface_downcast"
}

@test "stdlib_interface_field_assignment" {
    run_test "tests/stdlib_interface_field_assignment"
}

@test "stdlib_interface_handle_arguments" {
    run_test "tests/stdlib_interface_handle_arguments"
}

@test "stdlib_interface_ident_argument" {
    run_test "tests/stdlib_interface_ident_argument"
}

@test "stdlib_interface_index_assertion" {
    run_test "tests/stdlib_interface_index_assertion"
}

@test "stdlib_interface_map_key" {
    run_test "tests/stdlib_interface_map_key"
}

@test "stdlib_interface_map_value_assignment" {
    run_test "tests/stdlib_interface_map_value_assignment"
}

@test "stdlib_interface_named_return_defer" {
    run_test "tests/stdlib_interface_named_return_defer"
}

@test "stdlib_interface_range_assertion" {
    run_test "tests/stdlib_interface_range_assertion"
}

@test "stdlib_interface_range_value_short_decl" {
    run_test "tests/stdlib_interface_range_value_short_decl"
}

@test "stdlib_interface_results_copied" {
    run_test "tests/stdlib_interface_results_copied"
}

@test "stdlib_interface_results_copied_goroutines" {
    run_test "tests/stdlib_interface_results_copied_goroutines"
}

@test "stdlib_interface_return" {
    run_test "tests/stdlib_interface_return"
}

@test "stdlib_interface_return_variable" {
    run_test "tests/stdlib_interface_return_variable"
}

@test "stdlib_interface_selector_assertion" {
    run_test "tests/stdlib_interface_selector_assertion"
}

@test "stdlib_interface_slice_append_nil" {
    run_test "tests/stdlib_interface_slice_append_nil"
}

@test "stdlib_interface_slice_conversions" {
    run_test "tests/stdlib_interface_slice_conversions"
}

@test "stdlib_interface_slice_literal_range_value" {
    run_test "tests/stdlib_interface_slice_literal_range_value"
}

@test "stdlib_interface_slice_nil_compare" {
    run_test "tests/stdlib_interface_slice_nil_compare"
}

@test "stdlib_interface_struct_literal_concrete" {
    run_test "tests/stdlib_interface_struct_literal_concrete"
}

@test "stdlib_method_stubs" {
    run_test "tests/stdlib_method_stubs"
}

@test "stdlib_named_slice_type_switch" {
    run_test "tests/stdlib_named_slice_type_switch"
}

@test "stdlib_package_func_stubs" {
    run_test "tests/stdlib_package_func_stubs"
}

@test "stdlib_package_pointer_var" {
    run_test "tests/stdlib_package_pointer_var"
}

@test "stdlib_package_pointer_var_method" {
    run_test "tests/stdlib_package_pointer_var_method"
}

@test "stdlib_package_test_unicode_utf8_constants" {
    run_test "tests/stdlib_package_test_unicode_utf8_constants"
}

@test "stdlib_package_var_comparison" {
    run_test "tests/stdlib_package_var_comparison"
}

@test "stdlib_pointer_field_stub" {
    run_test "tests/stdlib_pointer_field_stub"
}

@test "stdlib_pointer_map_slice_values" {
    run_test "tests/stdlib_pointer_map_slice_values"
}

@test "stdlib_strings" {
    run_test "tests/stdlib_strings"
}

@test "stdlib_struct_field_map" {
    run_test "tests/stdlib_struct_field_map"
}

@test "stdlib_stub_value_comparison" {
    run_test "tests/stdlib_stub_value_comparison"
}

@test "stdlib_type_signatures" {
    run_test "tests/stdlib_type_signatures"
}

@test "stdlib_typed_const_index" {
    run_test "tests/stdlib_typed_const_index"
}

@test "stdlib_unknown_call_stays_local" {
    run_test "tests/stdlib_unknown_call_stays_local"
}

@test "stdlib_unknown_call_with_goroutine" {
    run_test "tests/stdlib_unknown_call_with_goroutine"
}

@test "stdout_partial_lines_order" {
    run_test "tests/stdout_partial_lines_order"
}

@test "strconv_errors_from_source" {
    run_test "tests/strconv_errors_from_source"
}

@test "strconv_from_source" {
    run_test "tests/strconv_from_source"
}

@test "strconv_itoa_wrapped_call" {
    run_test "tests/strconv_itoa_wrapped_call"
}

@test "strconv_parse" {
    run_test "tests/strconv_parse"
}

@test "strconv_parse_reused_string" {
    run_test "tests/strconv_parse_reused_string"
}

@test "strconv_parse_reused_string_goroutines" {
    run_test "tests/strconv_parse_reused_string_goroutines"
}

@test "strconv_quote_empty" {
    run_test "tests/strconv_quote_empty"
}

@test "string_append_rhs_changes_variable" {
    run_test "tests/string_append_rhs_changes_variable"
}

@test "string_append_rhs_changes_variable_goroutines" {
    run_test "tests/string_append_rhs_changes_variable_goroutines"
}

@test "string_append_sprintf_selector_slice" {
    run_test "tests/string_append_sprintf_selector_slice"
}

@test "string_builder" {
    run_test "tests/string_builder"
}

@test "string_builder_const" {
    run_test "tests/string_builder_const"
}

@test "string_builder_dynamic_concat" {
    run_test "tests/string_builder_dynamic_concat"
}

@test "string_builder_pointer" {
    run_test "tests/string_builder_pointer"
}

@test "string_builder_short_decl" {
    run_test "tests/string_builder_short_decl"
}

@test "string_interpolation" {
    run_test "tests/string_interpolation"
}

@test "string_map_parameter_keys" {
    run_test "tests/string_map_parameter_keys"
}

@test "string_methods_returning_defined_strings" {
    run_test "tests/string_methods_returning_defined_strings"
}

@test "string_methods_returning_defined_strings_goroutines" {
    run_test "tests/string_methods_returning_defined_strings_goroutines"
}

@test "string_of_integer_code_points" {
    run_test "tests/string_of_integer_code_points"
}

@test "string_of_nil_and_defined_rune_slices" {
    run_test "tests/string_of_nil_and_defined_rune_slices"
}

@test "string_of_pointed_defined_string" {
    run_test "tests/string_of_pointed_defined_string"
}

@test "string_of_pointed_defined_string_goroutines" {
    run_test "tests/string_of_pointed_defined_string_goroutines"
}

@test "string_range_values_are_runes" {
    run_test "tests/string_range_values_are_runes"
}

@test "string_range_values_are_runes_goroutines" {
    run_test "tests/string_range_values_are_runes_goroutines"
}

@test "string_range_var_repeated_index" {
    run_test "tests/string_range_var_repeated_index"
}

@test "stringer_arrays_printed_from_maps" {
    run_test "tests/stringer_arrays_printed_from_maps"
}

@test "strings_case_nested" {
    run_test "tests/strings_case_nested"
}

@test "strings_contains_rune_const_arg" {
    run_test "tests/strings_contains_rune_const_arg"
}

@test "strings_has_prefix_const_arg" {
    run_test "tests/strings_has_prefix_const_arg"
}

@test "strings_repeat_selector_count" {
    run_test "tests/strings_repeat_selector_count"
}

@test "strings_runes" {
    run_test "tests/strings_runes"
}

@test "strings_trim_space_index_expr" {
    run_test "tests/strings_trim_space_index_expr"
}

@test "strings_trim_space_slice_expr" {
    run_test "tests/strings_trim_space_slice_expr"
}

@test "struct_aliases_identical_to_spelled_out_structs" {
    run_test "tests/struct_aliases_identical_to_spelled_out_structs"
}

@test "struct_aliases_identical_to_spelled_out_structs_goroutines" {
    run_test "tests/struct_aliases_identical_to_spelled_out_structs_goroutines"
}

@test "struct_aliases_passed_compared_and_copied" {
    run_test "tests/struct_aliases_passed_compared_and_copied"
}

@test "struct_aliases_passed_compared_and_copied_goroutines" {
    run_test "tests/struct_aliases_passed_compared_and_copied_goroutines"
}

@test "struct_compare_literal" {
    run_test "tests/struct_compare_literal"
}

@test "struct_const_fields" {
    run_test "tests/struct_const_fields"
}

@test "struct_copy_slice_field" {
    run_test "tests/struct_copy_slice_field"
}

@test "struct_copy_slice_field_goroutines" {
    run_test "tests/struct_copy_slice_field_goroutines"
}

@test "struct_element_copies" {
    run_test "tests/struct_element_copies"
}

@test "struct_element_copies_goroutines" {
    run_test "tests/struct_element_copies_goroutines"
}

@test "struct_embedding" {
    run_test "tests/struct_embedding"
}

@test "struct_error_field_equality" {
    run_test "tests/struct_error_field_equality"
}

@test "struct_error_field_equality_goroutines" {
    run_test "tests/struct_error_field_equality_goroutines"
}

@test "struct_field_conversion_interface_box" {
    run_test "tests/struct_field_conversion_interface_box"
}

@test "struct_fields_from_map_entries_of_slices" {
    run_test "tests/struct_fields_from_map_entries_of_slices"
}

@test "struct_function_slice_field" {
    run_test "tests/struct_function_slice_field"
}

@test "struct_grids_from_empty_array_literals" {
    run_test "tests/struct_grids_from_empty_array_literals"
}

@test "struct_grids_from_empty_array_literals_goroutines" {
    run_test "tests/struct_grids_from_empty_array_literals_goroutines"
}

@test "struct_literal_omitted_fields" {
    run_test "tests/struct_literal_omitted_fields"
}

@test "struct_literal_omitted_fields_goroutines" {
    run_test "tests/struct_literal_omitted_fields_goroutines"
}

@test "struct_literal_selector_handle_fields" {
    run_test "tests/struct_literal_selector_handle_fields"
}

@test "struct_map_trait_value_display" {
    run_test "tests/struct_map_trait_value_display"
}

@test "struct_methods" {
    run_test "tests/struct_methods"
}

@test "struct_named_integer_map_key" {
    run_test "tests/struct_named_integer_map_key"
}

@test "struct_pointer_field_equality" {
    run_test "tests/struct_pointer_field_equality"
}

@test "struct_pointer_field_equality_goroutines" {
    run_test "tests/struct_pointer_field_equality_goroutines"
}

@test "struct_pointer_identity" {
    run_test "tests/struct_pointer_identity"
}

@test "struct_pointer_identity_goroutines" {
    run_test "tests/struct_pointer_identity_goroutines"
}

@test "struct_pointer_slice_format" {
    run_test "tests/struct_pointer_slice_format"
}

@test "struct_range_copy" {
    run_test "tests/struct_range_copy"
}

@test "struct_range_copy_goroutines" {
    run_test "tests/struct_range_copy_goroutines"
}

@test "struct_tags_reflection" {
    run_test "tests/struct_tags_reflection"
}

@test "struct_type_conversions" {
    run_test "tests/struct_type_conversions"
}

@test "struct_type_conversions_goroutines" {
    run_test "tests/struct_type_conversions_goroutines"
}

@test "struct_value_copy" {
    run_test "tests/struct_value_copy"
}

@test "struct_value_copy_goroutines" {
    run_test "tests/struct_value_copy_goroutines"
}

@test "struct_value_copy_stored" {
    run_test "tests/struct_value_copy_stored"
}

@test "struct_value_copy_stored_goroutines" {
    run_test "tests/struct_value_copy_stored_goroutines"
}

@test "struct_zero_value_fields" {
    run_test "tests/struct_zero_value_fields"
}

@test "structs_basic" {
    run_test "tests/structs_basic"
}

@test "structs_positional" {
    run_test "tests/structs_positional"
}

@test "stub_struct_zero_values" {
    run_test "tests/stub_struct_zero_values"
}

@test "stub_struct_zero_values_goroutines" {
    run_test "tests/stub_struct_zero_values_goroutines"
}

@test "substring_byte_and_rune_conversions" {
    run_test "tests/substring_byte_and_rune_conversions"
}

@test "substring_byte_and_rune_conversions_goroutines" {
    run_test "tests/substring_byte_and_rune_conversions_goroutines"
}

@test "switch_basic" {
    run_test "tests/switch_basic"
}

@test "switch_break_statements" {
    run_test "tests/switch_break_statements"
}

@test "switch_default_before_cases_with_fallthrough" {
    run_test "tests/switch_default_before_cases_with_fallthrough"
}

@test "switch_default_before_cases_with_fallthrough_goroutines" {
    run_test "tests/switch_default_before_cases_with_fallthrough_goroutines"
}

@test "switch_init_statement" {
    run_test "tests/switch_init_statement"
}

@test "switch_nil_case" {
    run_test "tests/switch_nil_case"
}

@test "switch_on_funcs_maps_and_slices_against_nil" {
    run_test "tests/switch_on_funcs_maps_and_slices_against_nil"
}

@test "switch_on_funcs_maps_and_slices_against_nil_goroutines" {
    run_test "tests/switch_on_funcs_maps_and_slices_against_nil_goroutines"
}

@test "switch_pointer_identity_concurrent" {
    run_test "tests/switch_pointer_identity_concurrent"
}

@test "switch_pointer_identity_single" {
    run_test "tests/switch_pointer_identity_single"
}

@test "switch_pointer_tag_once" {
    run_test "tests/switch_pointer_tag_once"
}

@test "switch_statements" {
    run_test "tests/switch_statements"
}

@test "switch_strings" {
    run_test "tests/switch_strings"
}

@test "sync_cond_lockers_and_barriers" {
    run_test "tests/sync_cond_lockers_and_barriers"
}

@test "sync_cond_wakes_waiters" {
    run_test "tests/sync_cond_wakes_waiters"
}

@test "sync_helper_fields_of_local_pointers" {
    run_test "tests/sync_helper_fields_of_local_pointers"
}

@test "sync_helper_fields_of_local_pointers_goroutines" {
    run_test "tests/sync_helper_fields_of_local_pointers_goroutines"
}

@test "sync_map_methods" {
    run_test "tests/sync_map_methods"
}

@test "sync_map_methods_goroutines" {
    run_test "tests/sync_map_methods_goroutines"
}

@test "sync_methods_on_fields_of_pointer_elements" {
    run_test "tests/sync_methods_on_fields_of_pointer_elements"
}

@test "sync_methods_on_fields_of_pointer_elements_goroutines" {
    run_test "tests/sync_methods_on_fields_of_pointer_elements_goroutines"
}

@test "sync_mutex_pointer_local" {
    run_test "tests/sync_mutex_pointer_local"
}

@test "sync_once" {
    run_test "tests/sync_once"
}

@test "sync_once_do_of_func_variables" {
    run_test "tests/sync_once_do_of_func_variables"
}

@test "sync_once_do_of_func_variables_goroutines" {
    run_test "tests/sync_once_do_of_func_variables_goroutines"
}

@test "sync_once_func_value_values" {
    run_test "tests/sync_once_func_value_values"
}

@test "sync_once_func_value_values_goroutines" {
    run_test "tests/sync_once_func_value_values_goroutines"
}

@test "sync_once_funcs_of_named_functions" {
    run_test "tests/sync_once_funcs_of_named_functions"
}

@test "sync_once_funcs_of_named_functions_goroutines" {
    run_test "tests/sync_once_funcs_of_named_functions_goroutines"
}

@test "sync_once_method_value" {
    run_test "tests/sync_once_method_value"
}

@test "sync_once_method_value_goroutines" {
    run_test "tests/sync_once_method_value_goroutines"
}

@test "sync_once_receiver_init" {
    run_test "tests/sync_once_receiver_init"
}

@test "sync_once_value_results_are_copies" {
    run_test "tests/sync_once_value_results_are_copies"
}

@test "sync_once_value_results_are_copies_goroutines" {
    run_test "tests/sync_once_value_results_are_copies_goroutines"
}

@test "sync_once_values_results_reassigned" {
    run_test "tests/sync_once_values_results_reassigned"
}

@test "sync_pointers_in_fields_and_collections" {
    run_test "tests/sync_pointers_in_fields_and_collections"
}

@test "sync_pool_get_put" {
    run_test "tests/sync_pool_get_put"
}

@test "sync_pool_get_put_goroutines" {
    run_test "tests/sync_pool_get_put_goroutines"
}

@test "sync_pool_zero_value" {
    run_test "tests/sync_pool_zero_value"
}

@test "sync_pools_release_values_after_two_collections" {
    run_test "tests/sync_pools_release_values_after_two_collections"
}

@test "taken_type_names_across_packages" {
    run_test "tests/taken_type_names_across_packages"
}

@test "text_scanner_ascii85_image_color_from_source" {
    run_test "tests/text_scanner_ascii85_image_color_from_source"
}

@test "text_scanner_ascii85_image_color_from_source_goroutines" {
    run_test "tests/text_scanner_ascii85_image_color_from_source_goroutines"
}

@test "text_tabwriter_from_source" {
    run_test "tests/text_tabwriter_from_source"
}

@test "tickers_basic" {
    run_test "tests/tickers_basic"
}

@test "time_duration_field_assignment" {
    run_test "tests/time_duration_field_assignment"
}

@test "time_from_source" {
    run_test "tests/time_from_source"
}

@test "time_local_zone_and_files" {
    run_test "tests/time_local_zone_and_files"
}

@test "time_operations" {
    run_test "tests/time_operations"
}

@test "time_sleep_duration_forms" {
    run_test "tests/time_sleep_duration_forms"
}

@test "time_source_shapes" {
    run_test "tests/time_source_shapes"
}

@test "time_source_shapes_goroutines" {
    run_test "tests/time_source_shapes_goroutines"
}

@test "time_zone_lookups" {
    run_test "tests/time_zone_lookups"
}

@test "timeouts_basic" {
    run_test "tests/timeouts_basic"
}

@test "timer_freed_address_reused" {
    run_test "tests/timer_freed_address_reused"
}

@test "timers_basic" {
    run_test "tests/timers_basic"
}

@test "tuple_results_from_fields" {
    run_test "tests/tuple_results_from_fields"
}

@test "tuple_results_from_fields_goroutines" {
    run_test "tests/tuple_results_from_fields_goroutines"
}

@test "tuple_return_reassignment" {
    run_test "tests/tuple_return_reassignment"
}

@test "type_assert_shadow_range" {
    run_test "tests/type_assert_shadow_range"
}

@test "type_assertion_arithmetic_operand" {
    run_test "tests/type_assertion_arithmetic_operand"
}

@test "type_assertion_arithmetic_operand_goroutines" {
    run_test "tests/type_assertion_arithmetic_operand_goroutines"
}

@test "type_assertion_method_receiver" {
    run_test "tests/type_assertion_method_receiver"
}

@test "type_assertion_panic_messages" {
    run_test "tests/type_assertion_panic_messages"
}

@test "type_assertion_panic_messages_goroutines" {
    run_test "tests/type_assertion_panic_messages_goroutines"
}

@test "type_assertion_pointer_argument" {
    run_test "tests/type_assertion_pointer_argument"
}

@test "type_assertion_simple" {
    run_test "tests/type_assertion_simple"
}

@test "type_assertion_struct_copies" {
    run_test "tests/type_assertion_struct_copies"
}

@test "type_assertion_struct_copies_goroutines" {
    run_test "tests/type_assertion_struct_copies_goroutines"
}

@test "type_assertions" {
    run_test "tests/type_assertions"
}

@test "type_conversions" {
    run_test "tests/type_conversions"
}

@test "type_embedding" {
    run_test "tests/type_embedding"
}

@test "type_named_like_helper_binding_dependency" {
    run_test "tests/type_named_like_helper_binding_dependency"
}

@test "type_named_like_helper_binding_goroutines" {
    run_test "tests/type_named_like_helper_binding_goroutines"
}

@test "type_named_like_helper_binding_taken_names" {
    run_test "tests/type_named_like_helper_binding_taken_names"
}

@test "type_parameters_passed_to_wider_constraints" {
    run_test "tests/type_parameters_passed_to_wider_constraints"
}

@test "type_switch_bindings_named_like_rust_keywords" {
    run_test "tests/type_switch_bindings_named_like_rust_keywords"
}

@test "type_switch_case_any" {
    run_test "tests/type_switch_case_any"
}

@test "type_switch_case_any_goroutines" {
    run_test "tests/type_switch_case_any_goroutines"
}

@test "type_switch_default_first" {
    run_test "tests/type_switch_default_first"
}

@test "type_switch_error_default" {
    run_test "tests/type_switch_error_default"
}

@test "type_switch_for_post" {
    run_test "tests/type_switch_for_post"
}

@test "type_switch_init_statement" {
    run_test "tests/type_switch_init_statement"
}

@test "type_switch_local_interface" {
    run_test "tests/type_switch_local_interface"
}

@test "type_switch_local_interface_stdlib_stringer" {
    run_test "tests/type_switch_local_interface_stdlib_stringer"
}

@test "type_switch_no_binding" {
    run_test "tests/type_switch_no_binding"
}

@test "type_switch_reentrant_subject" {
    run_test "tests/type_switch_reentrant_subject"
}

@test "type_switch_shadow_capture" {
    run_test "tests/type_switch_shadow_capture"
}

@test "type_switch_stdlib_selectors" {
    run_test "tests/type_switch_stdlib_selectors"
}

@test "type_switch_temporary_subject" {
    run_test "tests/type_switch_temporary_subject"
}

@test "type_switch_variables_assigned" {
    run_test "tests/type_switch_variables_assigned"
}

@test "type_switch_variables_assigned_goroutines" {
    run_test "tests/type_switch_variables_assigned_goroutines"
}

@test "typeblock_ptr_to_any_struct" {
    run_test "tests/typeblock_ptr_to_any_struct"
}

@test "typed_function_variables" {
    run_test "tests/typed_function_variables"
}

@test "typed_function_variables_goroutines" {
    run_test "tests/typed_function_variables_goroutines"
}

@test "typed_nil_method_result" {
    run_test "tests/typed_nil_method_result"
}

@test "typed_pointer_var_shares_pointee" {
    run_test "tests/typed_pointer_var_shares_pointee"
}

@test "typed_pointer_var_shares_pointee_goroutines" {
    run_test "tests/typed_pointer_var_shares_pointee_goroutines"
}

@test "typed_rune_array_elements" {
    run_test "tests/typed_rune_array_elements"
}

@test "typed_var_call_initializer" {
    run_test "tests/typed_var_call_initializer"
}

@test "typed_var_call_initializer_goroutines" {
    run_test "tests/typed_var_call_initializer_goroutines"
}

@test "typed_vars_initialized_with_slices" {
    run_test "tests/typed_vars_initialized_with_slices"
}

@test "types_config_check_bridge" {
    run_test "tests/types_config_check_bridge"
}

@test "types_named_like_rust_prelude_traits" {
    run_test "tests/types_named_like_rust_prelude_traits"
}

@test "unary_minus_unsigned" {
    run_test "tests/unary_minus_unsigned"
}

@test "unary_plus_bitwise_not" {
    run_test "tests/unary_plus_bitwise_not"
}

@test "unexported_field_string_methods" {
    run_test "tests/unexported_field_string_methods"
}

@test "unexported_field_string_methods_goroutines" {
    run_test "tests/unexported_field_string_methods_goroutines"
}

@test "unexported_fields_of_other_packages_stringers" {
    run_test "tests/unexported_fields_of_other_packages_stringers"
}

@test "unexported_fields_of_other_packages_stringers_goroutines" {
    run_test "tests/unexported_fields_of_other_packages_stringers_goroutines"
}

@test "unexported_fields_print_without_methods" {
    run_test "tests/unexported_fields_print_without_methods"
}

@test "unexported_fields_print_without_methods_goroutines" {
    run_test "tests/unexported_fields_print_without_methods_goroutines"
}

@test "unicode_classification" {
    run_test "tests/unicode_classification"
}

@test "unicode_utf8_from_source" {
    run_test "tests/unicode_utf8_from_source"
}

@test "unnamed_generic_interfaces_need_their_method_types" {
    run_test "tests/unnamed_generic_interfaces_need_their_method_types"
}

@test "unnamed_struct_map_key" {
    run_test "tests/unnamed_struct_map_key"
}

@test "unnamed_struct_map_key_across_files" {
    run_test "tests/unnamed_struct_map_key_across_files"
}

@test "unnamed_struct_map_key_alias_spelled_field" {
    run_test "tests/unnamed_struct_map_key_alias_spelled_field"
}

@test "unnamed_struct_map_key_array_fields" {
    run_test "tests/unnamed_struct_map_key_array_fields"
}

@test "unnamed_struct_map_key_goroutines" {
    run_test "tests/unnamed_struct_map_key_goroutines"
}

@test "unnamed_struct_map_key_named_struct_field" {
    run_test "tests/unnamed_struct_map_key_named_struct_field"
}

@test "unnamed_struct_map_key_nested" {
    run_test "tests/unnamed_struct_map_key_nested"
}

@test "unnamed_struct_map_key_omitted_fields" {
    run_test "tests/unnamed_struct_map_key_omitted_fields"
}

@test "unreachable_code_after_terminating_switch" {
    run_test "tests/unreachable_code_after_terminating_switch"
}

@test "unsafe_float_bits" {
    run_test "tests/unsafe_float_bits"
}

@test "unsafe_float_bits_goroutines" {
    run_test "tests/unsafe_float_bits_goroutines"
}

@test "unsafe_pointer_deref_assignment" {
    run_test "tests/unsafe_pointer_deref_assignment"
}

@test "unsafe_pointer_function_alias_nil" {
    run_test "tests/unsafe_pointer_function_alias_nil"
}

@test "unsafe_pointer_named_uintptr" {
    run_test "tests/unsafe_pointer_named_uintptr"
}

@test "unsafe_pointer_uintptr" {
    run_test "tests/unsafe_pointer_uintptr"
}

@test "unsafe_sizeof_alignof" {
    run_test "tests/unsafe_sizeof_alignof"
}

@test "unsafe_sizeof_comparison" {
    run_test "tests/unsafe_sizeof_comparison"
}

@test "url_parsing" {
    run_test "tests/url_parsing"
}

@test "utf8_encode_rune_array" {
    run_test "tests/utf8_encode_rune_array"
}

@test "value_prints_without_pointer_string" {
    run_test "tests/value_prints_without_pointer_string"
}

@test "value_prints_without_pointer_string_goroutines" {
    run_test "tests/value_prints_without_pointer_string_goroutines"
}

@test "value_receiver_address_builders" {
    run_test "tests/value_receiver_address_builders"
}

@test "value_receiver_address_builders_goroutines" {
    run_test "tests/value_receiver_address_builders_goroutines"
}

@test "value_receivers_compared_as_values" {
    run_test "tests/value_receivers_compared_as_values"
}

@test "value_receivers_compared_as_values_goroutines" {
    run_test "tests/value_receivers_compared_as_values_goroutines"
}

@test "values_basic" {
    run_test "tests/values_basic"
}

@test "var_decl_concrete_to_interface_box" {
    run_test "tests/var_decl_concrete_to_interface_box"
}

@test "var_groups_declare_in_order" {
    run_test "tests/var_groups_declare_in_order"
}

@test "var_len_make" {
    run_test "tests/var_len_make"
}

@test "variable_declarations" {
    run_test "tests/variable_declarations"
}

@test "variables_named_like_temporaries" {
    run_test "tests/variables_named_like_temporaries"
}

@test "variables_named_like_temporaries_goroutines" {
    run_test "tests/variables_named_like_temporaries_goroutines"
}

@test "variables_named_nil" {
    run_test "tests/variables_named_nil"
}

@test "variables_redeclared_after_for_loops" {
    run_test "tests/variables_redeclared_after_for_loops"
}

@test "variables_redeclared_after_for_loops_goroutines" {
    run_test "tests/variables_redeclared_after_for_loops_goroutines"
}

@test "variadic_address_selector_argument" {
    run_test "tests/variadic_address_selector_argument"
}

@test "variadic_any_arguments" {
    run_test "tests/variadic_any_arguments"
}

@test "variadic_call_without_arguments_is_nil" {
    run_test "tests/variadic_call_without_arguments_is_nil"
}

@test "variadic_call_without_arguments_is_nil_goroutines" {
    run_test "tests/variadic_call_without_arguments_is_nil_goroutines"
}

@test "variadic_existing_any_argument" {
    run_test "tests/variadic_existing_any_argument"
}

@test "variadic_function_value_empty" {
    run_test "tests/variadic_function_value_empty"
}

@test "variadic_functions" {
    run_test "tests/variadic_functions"
}

@test "variadic_local_interface_element" {
    run_test "tests/variadic_local_interface_element"
}

@test "variadic_method_any" {
    run_test "tests/variadic_method_any"
}

@test "variadic_method_arguments_read_from_fields" {
    run_test "tests/variadic_method_arguments_read_from_fields"
}

@test "variadic_method_arguments_read_from_fields_goroutines" {
    run_test "tests/variadic_method_arguments_read_from_fields_goroutines"
}

@test "variadic_mixed_expansion" {
    run_test "tests/variadic_mixed_expansion"
}

@test "variadic_nil_slice_element" {
    run_test "tests/variadic_nil_slice_element"
}

@test "variadic_pointer_field_arg" {
    run_test "tests/variadic_pointer_field_arg"
}

@test "variadic_selector_repeated_field" {
    run_test "tests/variadic_selector_repeated_field"
}

@test "variadic_spread_of_range_values" {
    run_test "tests/variadic_spread_of_range_values"
}

@test "variadic_tuple_result" {
    run_test "tests/variadic_tuple_result"
}

@test "variadic_tuple_result_goroutines" {
    run_test "tests/variadic_tuple_result_goroutines"
}

@test "vars_declared_from_global_pointers" {
    run_test "tests/vars_declared_from_global_pointers"
}

@test "vars_declared_from_global_pointers_goroutines" {
    run_test "tests/vars_declared_from_global_pointers_goroutines"
}

@test "waiters_sleep_through_other_channels" {
    run_test "tests/waiters_sleep_through_other_channels"
}

@test "waitgroup_sync" {
    run_test "tests/waitgroup_sync"
}

@test "word_count_bufio_strings" {
    run_test "tests/word_count_bufio_strings"
}

@test "worker_pools" {
    run_test "tests/worker_pools"
}

@test "wrap_everything" {
    run_test "tests/wrap_everything"
}

@test "wrap_simple" {
    run_test "tests/wrap_simple"
}

@test "wrapped_bool_field_conditions" {
    run_test "tests/wrapped_bool_field_conditions"
}

@test "wrapped_bool_not" {
    run_test "tests/wrapped_bool_not"
}

@test "wrapped_call_argument" {
    run_test "tests/wrapped_call_argument"
}

@test "zlib_base32_pem_from_source" {
    run_test "tests/zlib_base32_pem_from_source"
}

@test "zlib_base32_pem_from_source_goroutines" {
    run_test "tests/zlib_base32_pem_from_source_goroutines"
}

@test "XFAIL: a_method_as_a_value_keeps_its_receiver" {
    run_xfail_test "tests/XFAIL/a_method_as_a_value_keeps_its_receiver"
}

@test "XFAIL: addresses_of_elements_of_slice_or_array_unions" {
    run_xfail_test "tests/XFAIL/addresses_of_elements_of_slice_or_array_unions"
}

@test "XFAIL: alignof_type_parameters" {
    run_xfail_test "tests/XFAIL/alignof_type_parameters"
}

@test "XFAIL: append_grows_capacity_as_go_does" {
    run_xfail_test "tests/XFAIL/append_grows_capacity_as_go_does"
}

@test "XFAIL: append_past_the_largest_length_panics" {
    run_xfail_test "tests/XFAIL/append_past_the_largest_length_panics"
}

@test "XFAIL: appending_through_pointers" {
    run_xfail_test "tests/XFAIL/appending_through_pointers"
}

@test "XFAIL: array_slice_function_result" {
    run_xfail_test "tests/XFAIL/array_slice_function_result"
}

@test "XFAIL: assertion_names_types_alike" {
    run_xfail_test "tests/XFAIL/assertion_names_types_alike"
}

@test "XFAIL: atomic_operations_on_nil_pointers_panic" {
    run_xfail_test "tests/XFAIL/atomic_operations_on_nil_pointers_panic"
}

@test "XFAIL: blank_fields_and_array_slice_bounds" {
    run_xfail_test "tests/XFAIL/blank_fields_and_array_slice_bounds"
}

@test "XFAIL: buffered_channels_let_go_of_received_values" {
    run_xfail_test "tests/XFAIL/buffered_channels_let_go_of_received_values"
}

@test "XFAIL: builtin_operands_from_one_call" {
    run_xfail_test "tests/XFAIL/builtin_operands_from_one_call"
}

@test "XFAIL: builtin_print_floats_halfway" {
    run_xfail_test "tests/XFAIL/builtin_print_floats_halfway"
}

@test "XFAIL: call_stacks_report_go_positions" {
    run_xfail_test "tests/XFAIL/call_stacks_report_go_positions"
}

@test "XFAIL: calls_change_values_already_read" {
    run_xfail_test "tests/XFAIL/calls_change_values_already_read"
}

@test "XFAIL: cleanups_run_after_collection" {
    run_xfail_test "tests/XFAIL/cleanups_run_after_collection"
}

@test "XFAIL: collector_statistics_count_collections" {
    run_xfail_test "tests/XFAIL/collector_statistics_count_collections"
}

@test "XFAIL: comparisons_and_switches_of_mixed_types" {
    run_xfail_test "tests/XFAIL/comparisons_and_switches_of_mixed_types"
}

@test "XFAIL: complex64_products_and_quotients_round_once" {
    run_xfail_test "tests/XFAIL/complex64_products_and_quotients_round_once"
}

@test "XFAIL: complex_constants_converted_to_type_parameters" {
    run_xfail_test "tests/XFAIL/complex_constants_converted_to_type_parameters"
}

@test "XFAIL: constants_computed_as_go_computes_them" {
    run_xfail_test "tests/XFAIL/constants_computed_as_go_computes_them"
}

@test "XFAIL: constants_named_like_generated_code" {
    run_xfail_test "tests/XFAIL/constants_named_like_generated_code"
}

@test "XFAIL: constants_of_unions_of_numbers" {
    run_xfail_test "tests/XFAIL/constants_of_unions_of_numbers"
}

@test "XFAIL: conversions_of_text_type_parameters" {
    run_xfail_test "tests/XFAIL/conversions_of_text_type_parameters"
}

@test "XFAIL: copied_map_iterators_keep_their_entries" {
    run_xfail_test "tests/XFAIL/copied_map_iterators_keep_their_entries"
}

@test "XFAIL: crash_reports_for_nil_pointers_and_stack_overflows" {
    run_xfail_test "tests/XFAIL/crash_reports_for_nil_pointers_and_stack_overflows"
}

@test "XFAIL: cross_file_nil_receiver_helper_qualification" {
    run_xfail_test "tests/XFAIL/cross_file_nil_receiver_helper_qualification"
}

@test "XFAIL: cyclic_garbage_is_collected" {
    run_xfail_test "tests/XFAIL/cyclic_garbage_is_collected"
}

@test "XFAIL: deadlock_is_reported_once" {
    run_xfail_test "tests/XFAIL/deadlock_is_reported_once"
}

@test "XFAIL: deep_recursion_on_main_and_goroutines" {
    run_xfail_test "tests/XFAIL/deep_recursion_on_main_and_goroutines"
}

@test "XFAIL: deeply_nested_slice_and_map_literals" {
    run_xfail_test "tests/XFAIL/deeply_nested_slice_and_map_literals"
}

@test "XFAIL: deferred_and_spawned_prints" {
    run_xfail_test "tests/XFAIL/deferred_and_spawned_prints"
}

@test "XFAIL: deferred_calls_of_every_number_run" {
    run_xfail_test "tests/XFAIL/deferred_calls_of_every_number_run"
}

@test "XFAIL: deferred_calls_report_the_closing_brace" {
    run_xfail_test "tests/XFAIL/deferred_calls_report_the_closing_brace"
}

@test "XFAIL: deferred_calls_run_on_top_of_the_panicking_stack" {
    run_xfail_test "tests/XFAIL/deferred_calls_run_on_top_of_the_panicking_stack"
}

@test "XFAIL: deferred_calls_see_the_panics_beneath_them" {
    run_xfail_test "tests/XFAIL/deferred_calls_see_the_panics_beneath_them"
}

@test "XFAIL: deferred_literals_in_recursion_see_their_own_frames" {
    run_xfail_test "tests/XFAIL/deferred_literals_in_recursion_see_their_own_frames"
}

@test "XFAIL: deferred_literals_named_as_go_names_them" {
    run_xfail_test "tests/XFAIL/deferred_literals_named_as_go_names_them"
}

@test "XFAIL: deferred_made_functions_recover_only_in_their_own_call" {
    run_xfail_test "tests/XFAIL/deferred_made_functions_recover_only_in_their_own_call"
}

@test "XFAIL: deferred_panics_have_a_frame" {
    run_xfail_test "tests/XFAIL/deferred_panics_have_a_frame"
}

@test "XFAIL: directional_channel_types" {
    run_xfail_test "tests/XFAIL/directional_channel_types"
}

@test "XFAIL: discarded_reads_fault" {
    run_xfail_test "tests/XFAIL/discarded_reads_fault"
}

@test "XFAIL: elements_behind_a_pointer_to_a_named_type" {
    run_xfail_test "tests/XFAIL/elements_behind_a_pointer_to_a_named_type"
}

@test "XFAIL: embedded_local_aliases_name_their_types" {
    run_xfail_test "tests/XFAIL/embedded_local_aliases_name_their_types"
}

@test "XFAIL: empty_structs_and_no_results" {
    run_xfail_test "tests/XFAIL/empty_structs_and_no_results"
}

@test "XFAIL: encoding_gob_round_trip" {
    run_xfail_test "tests/XFAIL/encoding_gob_round_trip"
}

@test "XFAIL: encoding_xml_round_trip" {
    run_xfail_test "tests/XFAIL/encoding_xml_round_trip"
}

@test "XFAIL: error_array_pointer_equality" {
    run_xfail_test "tests/XFAIL/error_array_pointer_equality"
}

@test "XFAIL: error_array_pointer_equality_goroutines" {
    run_xfail_test "tests/XFAIL/error_array_pointer_equality_goroutines"
}

@test "XFAIL: error_equality_concrete" {
    run_xfail_test "tests/XFAIL/error_equality_concrete"
}

@test "XFAIL: error_equality_concrete_goroutines" {
    run_xfail_test "tests/XFAIL/error_equality_concrete_goroutines"
}

@test "XFAIL: every_bound_of_a_slice_expression" {
    run_xfail_test "tests/XFAIL/every_bound_of_a_slice_expression"
}

@test "XFAIL: exec_cmd_env_process" {
    run_xfail_test "tests/XFAIL/exec_cmd_env_process"
}

@test "XFAIL: exec_cmd_env_process_goroutines" {
    run_xfail_test "tests/XFAIL/exec_cmd_env_process_goroutines"
}

@test "XFAIL: exec_cmd_environ_non_utf8" {
    run_xfail_test "tests/XFAIL/exec_cmd_environ_non_utf8"
}

@test "XFAIL: exec_cmd_environ_non_utf8_goroutines" {
    run_xfail_test "tests/XFAIL/exec_cmd_environ_non_utf8_goroutines"
}

@test "XFAIL: exec_command_context_cancel" {
    run_xfail_test "tests/XFAIL/exec_command_context_cancel"
}

@test "XFAIL: exec_command_context_cancel_goroutines" {
    run_xfail_test "tests/XFAIL/exec_command_context_cancel_goroutines"
}

@test "XFAIL: exec_command_non_utf8_argv" {
    run_xfail_test "tests/XFAIL/exec_command_non_utf8_argv"
}

@test "XFAIL: exec_command_non_utf8_argv_goroutines" {
    run_xfail_test "tests/XFAIL/exec_command_non_utf8_argv_goroutines"
}

@test "XFAIL: exec_command_non_utf8_dir" {
    run_xfail_test "tests/XFAIL/exec_command_non_utf8_dir"
}

@test "XFAIL: exec_command_non_utf8_dir_goroutines" {
    run_xfail_test "tests/XFAIL/exec_command_non_utf8_dir_goroutines"
}

@test "XFAIL: exec_commands_from_several_goroutines" {
    run_xfail_test "tests/XFAIL/exec_commands_from_several_goroutines"
}

@test "XFAIL: fallthrough_after_a_label" {
    run_xfail_test "tests/XFAIL/fallthrough_after_a_label"
}

@test "XFAIL: faults_are_recovered_by_every_kind_of_deferred_function" {
    run_xfail_test "tests/XFAIL/faults_are_recovered_by_every_kind_of_deferred_function"
}

@test "XFAIL: faults_are_recovered_in_every_place_they_happen" {
    run_xfail_test "tests/XFAIL/faults_are_recovered_in_every_place_they_happen"
}

@test "XFAIL: faults_at_unexpected_addresses_panic_when_asked" {
    run_xfail_test "tests/XFAIL/faults_at_unexpected_addresses_panic_when_asked"
}

@test "XFAIL: faults_keep_go_s_reports_whatever_os_signal_is_told" {
    run_xfail_test "tests/XFAIL/faults_keep_go_s_reports_whatever_os_signal_is_told"
}

@test "XFAIL: fifty_thousand_waiting_goroutines" {
    run_xfail_test "tests/XFAIL/fifty_thousand_waiting_goroutines"
}

@test "XFAIL: file_operations" {
    run_xfail_test "tests/XFAIL/file_operations"
}

@test "XFAIL: filepath_eval_symlinks_non_utf8" {
    run_xfail_test "tests/XFAIL/filepath_eval_symlinks_non_utf8"
}

@test "XFAIL: filepath_eval_symlinks_non_utf8_goroutines" {
    run_xfail_test "tests/XFAIL/filepath_eval_symlinks_non_utf8_goroutines"
}

@test "XFAIL: files_opened_by_system_calls_take_go_s_numbers" {
    run_xfail_test "tests/XFAIL/files_opened_by_system_calls_take_go_s_numbers"
}

@test "XFAIL: finalizers_run_after_collection" {
    run_xfail_test "tests/XFAIL/finalizers_run_after_collection"
}

@test "XFAIL: finalizers_run_when_only_function_values_remain" {
    run_xfail_test "tests/XFAIL/finalizers_run_when_only_function_values_remain"
}

@test "XFAIL: float_default_rounding_tie" {
    run_xfail_test "tests/XFAIL/float_default_rounding_tie"
}

@test "XFAIL: fmt_scan_defined_type" {
    run_xfail_test "tests/XFAIL/fmt_scan_defined_type"
}

@test "XFAIL: function_literals_have_their_names" {
    run_xfail_test "tests/XFAIL/function_literals_have_their_names"
}

@test "XFAIL: function_values_have_one_address" {
    run_xfail_test "tests/XFAIL/function_values_have_one_address"
}

@test "XFAIL: function_values_hold_their_code" {
    run_xfail_test "tests/XFAIL/function_values_hold_their_code"
}

@test "XFAIL: function_values_name_their_functions" {
    run_xfail_test "tests/XFAIL/function_values_name_their_functions"
}

@test "XFAIL: functions_named_like_the_runtimes_own" {
    run_xfail_test "tests/XFAIL/functions_named_like_the_runtimes_own"
}

@test "XFAIL: functions_with_many_parameters" {
    run_xfail_test "tests/XFAIL/functions_with_many_parameters"
}

@test "XFAIL: functions_with_many_results" {
    run_xfail_test "tests/XFAIL/functions_with_many_results"
}

@test "XFAIL: generic_closures_and_range_bodies_report_go_lines" {
    run_xfail_test "tests/XFAIL/generic_closures_and_range_bodies_report_go_lines"
}

@test "XFAIL: generic_complex_numbers" {
    run_xfail_test "tests/XFAIL/generic_complex_numbers"
}

@test "XFAIL: generic_interface_conversions" {
    run_xfail_test "tests/XFAIL/generic_interface_conversions"
}

@test "XFAIL: generic_methods" {
    run_xfail_test "tests/XFAIL/generic_methods"
}

@test "XFAIL: generic_methods_match_by_signature" {
    run_xfail_test "tests/XFAIL/generic_methods_match_by_signature"
}

@test "XFAIL: generic_named_types_printed_with_type_arguments" {
    run_xfail_test "tests/XFAIL/generic_named_types_printed_with_type_arguments"
}

@test "XFAIL: generic_struct_instances_compare_by_their_fields" {
    run_xfail_test "tests/XFAIL/generic_struct_instances_compare_by_their_fields"
}

@test "XFAIL: generic_types_declared_in_generic_functions" {
    run_xfail_test "tests/XFAIL/generic_types_declared_in_generic_functions"
}

@test "XFAIL: go_embed_files_and_fs" {
    run_xfail_test "tests/XFAIL/go_embed_files_and_fs"
}

@test "XFAIL: go_embed_into_named_types" {
    run_xfail_test "tests/XFAIL/go_embed_into_named_types"
}

@test "XFAIL: go_embed_names_with_spaces" {
    run_xfail_test "tests/XFAIL/go_embed_names_with_spaces"
}

@test "XFAIL: godebug_counts_what_a_setting_changed" {
    run_xfail_test "tests/XFAIL/godebug_counts_what_a_setting_changed"
}

@test "XFAIL: godebug_settings_come_from_the_module" {
    run_xfail_test "tests/XFAIL/godebug_settings_come_from_the_module"
}

@test "XFAIL: goexit_in_main" {
    run_xfail_test "tests/XFAIL/goexit_in_main"
}

@test "XFAIL: goroutines_read_a_map_filtered_in_a_range" {
    run_xfail_test "tests/XFAIL/goroutines_read_a_map_filtered_in_a_range"
}

@test "XFAIL: goroutines_run_while_the_one_that_woke_them_is_busy" {
    run_xfail_test "tests/XFAIL/goroutines_run_while_the_one_that_woke_them_is_busy"
}

@test "XFAIL: goto_out_of_a_range_over_a_function" {
    run_xfail_test "tests/XFAIL/goto_out_of_a_range_over_a_function"
}

@test "XFAIL: goto_two_labels_on_one_statement" {
    run_xfail_test "tests/XFAIL/goto_two_labels_on_one_statement"
}

@test "XFAIL: hashes_of_comparable_values" {
    run_xfail_test "tests/XFAIL/hashes_of_comparable_values"
}

@test "XFAIL: html_template_escaping" {
    run_xfail_test "tests/XFAIL/html_template_escaping"
}

@test "XFAIL: http_client" {
    run_xfail_test "tests/XFAIL/http_client"
}

@test "XFAIL: http_server_and_client_over_loopback" {
    run_xfail_test "tests/XFAIL/http_server_and_client_over_loopback"
}

@test "XFAIL: identical_functions_and_tails_report_their_own_lines" {
    run_xfail_test "tests/XFAIL/identical_functions_and_tails_report_their_own_lines"
}

@test "XFAIL: index_through_pointer_to_slice_element" {
    run_xfail_test "tests/XFAIL/index_through_pointer_to_slice_element"
}

@test "XFAIL: interface_values_in_every_place" {
    run_xfail_test "tests/XFAIL/interface_values_in_every_place"
}

@test "XFAIL: invalid_utf8_copy_string" {
    run_xfail_test "tests/XFAIL/invalid_utf8_copy_string"
}

@test "XFAIL: invalid_utf8_copy_string_goroutines" {
    run_xfail_test "tests/XFAIL/invalid_utf8_copy_string_goroutines"
}

@test "XFAIL: invalid_utf8_fmt_hex" {
    run_xfail_test "tests/XFAIL/invalid_utf8_fmt_hex"
}

@test "XFAIL: invalid_utf8_fmt_hex_goroutines" {
    run_xfail_test "tests/XFAIL/invalid_utf8_fmt_hex_goroutines"
}

@test "XFAIL: invalid_utf8_fmt_mixed_bool" {
    run_xfail_test "tests/XFAIL/invalid_utf8_fmt_mixed_bool"
}

@test "XFAIL: invalid_utf8_fmt_mixed_bool_goroutines" {
    run_xfail_test "tests/XFAIL/invalid_utf8_fmt_mixed_bool_goroutines"
}

@test "XFAIL: invalid_utf8_fmt_mixed_integer_verbs" {
    run_xfail_test "tests/XFAIL/invalid_utf8_fmt_mixed_integer_verbs"
}

@test "XFAIL: invalid_utf8_fmt_mixed_integer_verbs_goroutines" {
    run_xfail_test "tests/XFAIL/invalid_utf8_fmt_mixed_integer_verbs_goroutines"
}

@test "XFAIL: invalid_utf8_fmt_sprint" {
    run_xfail_test "tests/XFAIL/invalid_utf8_fmt_sprint"
}

@test "XFAIL: invalid_utf8_fmt_sprint_goroutines" {
    run_xfail_test "tests/XFAIL/invalid_utf8_fmt_sprint_goroutines"
}

@test "XFAIL: invalid_utf8_fmt_writer" {
    run_xfail_test "tests/XFAIL/invalid_utf8_fmt_writer"
}

@test "XFAIL: invalid_utf8_fmt_writer_goroutines" {
    run_xfail_test "tests/XFAIL/invalid_utf8_fmt_writer_goroutines"
}

@test "XFAIL: invalid_utf8_sort_strings" {
    run_xfail_test "tests/XFAIL/invalid_utf8_sort_strings"
}

@test "XFAIL: invalid_utf8_sort_strings_goroutines" {
    run_xfail_test "tests/XFAIL/invalid_utf8_sort_strings_goroutines"
}

@test "XFAIL: invalid_utf8_strconv_quote" {
    run_xfail_test "tests/XFAIL/invalid_utf8_strconv_quote"
}

@test "XFAIL: invalid_utf8_strconv_quote_goroutines" {
    run_xfail_test "tests/XFAIL/invalid_utf8_strconv_quote_goroutines"
}

@test "XFAIL: invalid_utf8_string_bytes" {
    run_xfail_test "tests/XFAIL/invalid_utf8_string_bytes"
}

@test "XFAIL: invalid_utf8_string_bytes_goroutines" {
    run_xfail_test "tests/XFAIL/invalid_utf8_string_bytes_goroutines"
}

@test "XFAIL: invalid_utf8_string_ordering" {
    run_xfail_test "tests/XFAIL/invalid_utf8_string_ordering"
}

@test "XFAIL: invalid_utf8_string_ordering_goroutines" {
    run_xfail_test "tests/XFAIL/invalid_utf8_string_ordering_goroutines"
}

@test "XFAIL: invalid_utf8_string_range" {
    run_xfail_test "tests/XFAIL/invalid_utf8_string_range"
}

@test "XFAIL: invalid_utf8_string_range_goroutines" {
    run_xfail_test "tests/XFAIL/invalid_utf8_string_range_goroutines"
}

@test "XFAIL: invalid_utf8_strings_case" {
    run_xfail_test "tests/XFAIL/invalid_utf8_strings_case"
}

@test "XFAIL: invalid_utf8_strings_case_goroutines" {
    run_xfail_test "tests/XFAIL/invalid_utf8_strings_case_goroutines"
}

@test "XFAIL: invalid_utf8_strings_equal_fold" {
    run_xfail_test "tests/XFAIL/invalid_utf8_strings_equal_fold"
}

@test "XFAIL: invalid_utf8_strings_equal_fold_goroutines" {
    run_xfail_test "tests/XFAIL/invalid_utf8_strings_equal_fold_goroutines"
}

@test "XFAIL: invalid_utf8_strings_join" {
    run_xfail_test "tests/XFAIL/invalid_utf8_strings_join"
}

@test "XFAIL: invalid_utf8_strings_join_goroutines" {
    run_xfail_test "tests/XFAIL/invalid_utf8_strings_join_goroutines"
}

@test "XFAIL: invalid_utf8_strings_repeat" {
    run_xfail_test "tests/XFAIL/invalid_utf8_strings_repeat"
}

@test "XFAIL: invalid_utf8_strings_repeat_goroutines" {
    run_xfail_test "tests/XFAIL/invalid_utf8_strings_repeat_goroutines"
}

@test "XFAIL: invalid_utf8_strings_replace" {
    run_xfail_test "tests/XFAIL/invalid_utf8_strings_replace"
}

@test "XFAIL: invalid_utf8_strings_replace_goroutines" {
    run_xfail_test "tests/XFAIL/invalid_utf8_strings_replace_goroutines"
}

@test "XFAIL: invalid_utf8_strings_runes" {
    run_xfail_test "tests/XFAIL/invalid_utf8_strings_runes"
}

@test "XFAIL: invalid_utf8_strings_runes_goroutines" {
    run_xfail_test "tests/XFAIL/invalid_utf8_strings_runes_goroutines"
}

@test "XFAIL: invalid_utf8_strings_search" {
    run_xfail_test "tests/XFAIL/invalid_utf8_strings_search"
}

@test "XFAIL: invalid_utf8_strings_search_goroutines" {
    run_xfail_test "tests/XFAIL/invalid_utf8_strings_search_goroutines"
}

@test "XFAIL: invalid_utf8_strings_split" {
    run_xfail_test "tests/XFAIL/invalid_utf8_strings_split"
}

@test "XFAIL: invalid_utf8_strings_split_goroutines" {
    run_xfail_test "tests/XFAIL/invalid_utf8_strings_split_goroutines"
}

@test "XFAIL: invalid_utf8_strings_substrings" {
    run_xfail_test "tests/XFAIL/invalid_utf8_strings_substrings"
}

@test "XFAIL: invalid_utf8_strings_substrings_goroutines" {
    run_xfail_test "tests/XFAIL/invalid_utf8_strings_substrings_goroutines"
}

@test "XFAIL: invalid_utf8_strings_trim_cutset" {
    run_xfail_test "tests/XFAIL/invalid_utf8_strings_trim_cutset"
}

@test "XFAIL: invalid_utf8_strings_trim_cutset_goroutines" {
    run_xfail_test "tests/XFAIL/invalid_utf8_strings_trim_cutset_goroutines"
}

@test "XFAIL: invalid_utf8_strings_trim_space" {
    run_xfail_test "tests/XFAIL/invalid_utf8_strings_trim_space"
}

@test "XFAIL: invalid_utf8_strings_trim_space_goroutines" {
    run_xfail_test "tests/XFAIL/invalid_utf8_strings_trim_space_goroutines"
}

@test "XFAIL: json_decode_into_structs_maps_and_pointers" {
    run_xfail_test "tests/XFAIL/json_decode_into_structs_maps_and_pointers"
}

@test "XFAIL: large_values_live_on_the_heap" {
    run_xfail_test "tests/XFAIL/large_values_live_on_the_heap"
}

@test "XFAIL: large_zero_variables" {
    run_xfail_test "tests/XFAIL/large_zero_variables"
}

@test "XFAIL: least_and_greatest_of_nans" {
    run_xfail_test "tests/XFAIL/least_and_greatest_of_nans"
}

@test "XFAIL: letters_rust_refuses" {
    run_xfail_test "tests/XFAIL/letters_rust_refuses"
}

@test "XFAIL: library_calls_are_left_by_panics_and_goexit" {
    run_xfail_test "tests/XFAIL/library_calls_are_left_by_panics_and_goexit"
}

@test "XFAIL: library_methods_found_only_at_run_time" {
    run_xfail_test "tests/XFAIL/library_methods_found_only_at_run_time"
}

@test "XFAIL: library_packages_imported_only_to_register" {
    run_xfail_test "tests/XFAIL/library_packages_imported_only_to_register"
}

@test "XFAIL: library_packages_start_in_go_s_order" {
    run_xfail_test "tests/XFAIL/library_packages_start_in_go_s_order"
}

@test "XFAIL: linked_variables" {
    run_xfail_test "tests/XFAIL/linked_variables"
}

@test "XFAIL: linkname_with_other_types" {
    run_xfail_test "tests/XFAIL/linkname_with_other_types"
}

@test "XFAIL: literals_that_call_themselves" {
    run_xfail_test "tests/XFAIL/literals_that_call_themselves"
}

@test "XFAIL: local_type_tables" {
    run_xfail_test "tests/XFAIL/local_type_tables"
}

@test "XFAIL: locked_goroutines_stay_put" {
    run_xfail_test "tests/XFAIL/locked_goroutines_stay_put"
}

@test "XFAIL: loops_follow_their_own_module_s_go_version" {
    run_xfail_test "tests/XFAIL/loops_follow_their_own_module_s_go_version"
}

@test "XFAIL: loops_share_their_variables_before_go_1_22" {
    run_xfail_test "tests/XFAIL/loops_share_their_variables_before_go_1_22"
}

@test "XFAIL: loops_take_their_step_on_continue" {
    run_xfail_test "tests/XFAIL/loops_take_their_step_on_continue"
}

@test "XFAIL: main_returns_past_a_stuck_deferred_call" {
    run_xfail_test "tests/XFAIL/main_returns_past_a_stuck_deferred_call"
}

@test "XFAIL: make_evaluates_its_length_once" {
    run_xfail_test "tests/XFAIL/make_evaluates_its_length_once"
}

@test "XFAIL: make_func_assigns_its_results" {
    run_xfail_test "tests/XFAIL/make_func_assigns_its_results"
}

@test "XFAIL: map_entries_and_range_targets_in_order" {
    run_xfail_test "tests/XFAIL/map_entries_and_range_targets_in_order"
}

@test "XFAIL: map_op_assign_hashes_its_key_once" {
    run_xfail_test "tests/XFAIL/map_op_assign_hashes_its_key_once"
}

@test "XFAIL: map_range_that_deletes_and_breaks_takes_linear_time" {
    run_xfail_test "tests/XFAIL/map_range_that_deletes_and_breaks_takes_linear_time"
}

@test "XFAIL: maps_hold_many_nan_keys_in_linear_time" {
    run_xfail_test "tests/XFAIL/maps_hold_many_nan_keys_in_linear_time"
}

@test "XFAIL: math_functions_give_the_bits_go_s_instructions_give" {
    run_xfail_test "tests/XFAIL/math_functions_give_the_bits_go_s_instructions_give"
}

@test "XFAIL: memory_statistics_add_up" {
    run_xfail_test "tests/XFAIL/memory_statistics_add_up"
}

@test "XFAIL: method_expression_type_operand_init_order" {
    run_xfail_test "tests/XFAIL/method_expression_type_operand_init_order"
}

@test "XFAIL: method_functions_called_without_naming_their_types" {
    run_xfail_test "tests/XFAIL/method_functions_called_without_naming_their_types"
}

@test "XFAIL: methods_called_with_a_dot" {
    run_xfail_test "tests/XFAIL/methods_called_with_a_dot"
}

@test "XFAIL: methods_with_their_own_type_parameters" {
    run_xfail_test "tests/XFAIL/methods_with_their_own_type_parameters"
}

@test "XFAIL: named_complex_arithmetic" {
    run_xfail_test "tests/XFAIL/named_complex_arithmetic"
}

@test "XFAIL: named_complex_arithmetic_goroutines" {
    run_xfail_test "tests/XFAIL/named_complex_arithmetic_goroutines"
}

@test "XFAIL: named_complex_values" {
    run_xfail_test "tests/XFAIL/named_complex_values"
}

@test "XFAIL: named_complex_values_goroutines" {
    run_xfail_test "tests/XFAIL/named_complex_values_goroutines"
}

@test "XFAIL: named_func_types_have_signatures" {
    run_xfail_test "tests/XFAIL/named_func_types_have_signatures"
}

@test "XFAIL: named_interface_types_keep_their_identity" {
    run_xfail_test "tests/XFAIL/named_interface_types_keep_their_identity"
}

@test "XFAIL: named_pointer_type_fields" {
    run_xfail_test "tests/XFAIL/named_pointer_type_fields"
}

@test "XFAIL: names_ending_in_underscores" {
    run_xfail_test "tests/XFAIL/names_ending_in_underscores"
}

@test "XFAIL: names_that_unicode_makes_alike" {
    run_xfail_test "tests/XFAIL/names_that_unicode_makes_alike"
}

@test "XFAIL: negative_index_panics_name_the_index" {
    run_xfail_test "tests/XFAIL/negative_index_panics_name_the_index"
}

@test "XFAIL: neighboring_methods" {
    run_xfail_test "tests/XFAIL/neighboring_methods"
}

@test "XFAIL: new_of_a_value" {
    run_xfail_test "tests/XFAIL/new_of_a_value"
}

@test "XFAIL: nil_function_called_after_its_arguments" {
    run_xfail_test "tests/XFAIL/nil_function_called_after_its_arguments"
}

@test "XFAIL: nil_guarded_slice_element_field" {
    run_xfail_test "tests/XFAIL/nil_guarded_slice_element_field"
}

@test "XFAIL: nil_in_every_place" {
    run_xfail_test "tests/XFAIL/nil_in_every_place"
}

@test "XFAIL: nil_list_len" {
    run_xfail_test "tests/XFAIL/nil_list_len"
}

@test "XFAIL: nil_pointers_dereferenced_for_methods_and_ranges" {
    run_xfail_test "tests/XFAIL/nil_pointers_dereferenced_for_methods_and_ranges"
}

@test "XFAIL: nil_projection_bounds" {
    run_xfail_test "tests/XFAIL/nil_projection_bounds"
}

@test "XFAIL: numbers_and_the_types_they_take" {
    run_xfail_test "tests/XFAIL/numbers_and_the_types_they_take"
}

@test "XFAIL: offsetof_generic_fields" {
    run_xfail_test "tests/XFAIL/offsetof_generic_fields"
}

@test "XFAIL: operands_copied_before_a_later_call" {
    run_xfail_test "tests/XFAIL/operands_copied_before_a_later_call"
}

@test "XFAIL: operands_read_in_gc_order" {
    run_xfail_test "tests/XFAIL/operands_read_in_gc_order"
}

@test "XFAIL: operands_run_in_order_in_every_statement" {
    run_xfail_test "tests/XFAIL/operands_run_in_order_in_every_statement"
}

@test "XFAIL: operators_grouped_as_go_groups_them" {
    run_xfail_test "tests/XFAIL/operators_grouped_as_go_groups_them"
}

@test "XFAIL: os_args_non_utf8" {
    run_xfail_test "tests/XFAIL/os_args_non_utf8"
}

@test "XFAIL: os_args_non_utf8_goroutines" {
    run_xfail_test "tests/XFAIL/os_args_non_utf8_goroutines"
}

@test "XFAIL: os_chdir_paths" {
    run_xfail_test "tests/XFAIL/os_chdir_paths"
}

@test "XFAIL: os_chdir_paths_goroutines" {
    run_xfail_test "tests/XFAIL/os_chdir_paths_goroutines"
}

@test "XFAIL: os_clearenv" {
    run_xfail_test "tests/XFAIL/os_clearenv"
}

@test "XFAIL: os_clearenv_goroutines" {
    run_xfail_test "tests/XFAIL/os_clearenv_goroutines"
}

@test "XFAIL: os_create_remove_non_utf8" {
    run_xfail_test "tests/XFAIL/os_create_remove_non_utf8"
}

@test "XFAIL: os_create_remove_non_utf8_goroutines" {
    run_xfail_test "tests/XFAIL/os_create_remove_non_utf8_goroutines"
}

@test "XFAIL: os_environ_non_utf8" {
    run_xfail_test "tests/XFAIL/os_environ_non_utf8"
}

@test "XFAIL: os_environ_non_utf8_goroutines" {
    run_xfail_test "tests/XFAIL/os_environ_non_utf8_goroutines"
}

@test "XFAIL: os_file_path_non_utf8" {
    run_xfail_test "tests/XFAIL/os_file_path_non_utf8"
}

@test "XFAIL: os_file_path_non_utf8_goroutines" {
    run_xfail_test "tests/XFAIL/os_file_path_non_utf8_goroutines"
}

@test "XFAIL: os_getenv_non_utf8" {
    run_xfail_test "tests/XFAIL/os_getenv_non_utf8"
}

@test "XFAIL: os_getenv_non_utf8_goroutines" {
    run_xfail_test "tests/XFAIL/os_getenv_non_utf8_goroutines"
}

@test "XFAIL: os_getpid" {
    run_xfail_test "tests/XFAIL/os_getpid"
}

@test "XFAIL: os_getpid_goroutines" {
    run_xfail_test "tests/XFAIL/os_getpid_goroutines"
}

@test "XFAIL: os_getwd_non_utf8" {
    run_xfail_test "tests/XFAIL/os_getwd_non_utf8"
}

@test "XFAIL: os_getwd_non_utf8_goroutines" {
    run_xfail_test "tests/XFAIL/os_getwd_non_utf8_goroutines"
}

@test "XFAIL: os_link_paths" {
    run_xfail_test "tests/XFAIL/os_link_paths"
}

@test "XFAIL: os_link_paths_goroutines" {
    run_xfail_test "tests/XFAIL/os_link_paths_goroutines"
}

@test "XFAIL: os_long_paths" {
    run_xfail_test "tests/XFAIL/os_long_paths"
}

@test "XFAIL: os_lookup_env_non_utf8" {
    run_xfail_test "tests/XFAIL/os_lookup_env_non_utf8"
}

@test "XFAIL: os_lookup_env_non_utf8_goroutines" {
    run_xfail_test "tests/XFAIL/os_lookup_env_non_utf8_goroutines"
}

@test "XFAIL: os_mkdir_paths" {
    run_xfail_test "tests/XFAIL/os_mkdir_paths"
}

@test "XFAIL: os_mkdir_paths_goroutines" {
    run_xfail_test "tests/XFAIL/os_mkdir_paths_goroutines"
}

@test "XFAIL: os_mkdirall_non_utf8" {
    run_xfail_test "tests/XFAIL/os_mkdirall_non_utf8"
}

@test "XFAIL: os_mkdirall_non_utf8_goroutines" {
    run_xfail_test "tests/XFAIL/os_mkdirall_non_utf8_goroutines"
}

@test "XFAIL: os_open_readdir_non_utf8" {
    run_xfail_test "tests/XFAIL/os_open_readdir_non_utf8"
}

@test "XFAIL: os_open_readdir_non_utf8_goroutines" {
    run_xfail_test "tests/XFAIL/os_open_readdir_non_utf8_goroutines"
}

@test "XFAIL: os_readdir_non_utf8" {
    run_xfail_test "tests/XFAIL/os_readdir_non_utf8"
}

@test "XFAIL: os_readdir_non_utf8_goroutines" {
    run_xfail_test "tests/XFAIL/os_readdir_non_utf8_goroutines"
}

@test "XFAIL: os_remove_all" {
    run_xfail_test "tests/XFAIL/os_remove_all"
}

@test "XFAIL: os_remove_all_goroutines" {
    run_xfail_test "tests/XFAIL/os_remove_all_goroutines"
}

@test "XFAIL: os_rename_paths" {
    run_xfail_test "tests/XFAIL/os_rename_paths"
}

@test "XFAIL: os_rename_paths_goroutines" {
    run_xfail_test "tests/XFAIL/os_rename_paths_goroutines"
}

@test "XFAIL: os_setenv_unsetenv" {
    run_xfail_test "tests/XFAIL/os_setenv_unsetenv"
}

@test "XFAIL: os_setenv_unsetenv_goroutines" {
    run_xfail_test "tests/XFAIL/os_setenv_unsetenv_goroutines"
}

@test "XFAIL: os_signal_notify_ignore_stop" {
    run_xfail_test "tests/XFAIL/os_signal_notify_ignore_stop"
}

@test "XFAIL: os_stat_lstat_fileinfo_mode" {
    run_xfail_test "tests/XFAIL/os_stat_lstat_fileinfo_mode"
}

@test "XFAIL: os_stat_lstat_fileinfo_mode_goroutines" {
    run_xfail_test "tests/XFAIL/os_stat_lstat_fileinfo_mode_goroutines"
}

@test "XFAIL: os_stat_lstat_non_utf8" {
    run_xfail_test "tests/XFAIL/os_stat_lstat_non_utf8"
}

@test "XFAIL: os_stat_lstat_non_utf8_goroutines" {
    run_xfail_test "tests/XFAIL/os_stat_lstat_non_utf8_goroutines"
}

@test "XFAIL: os_symlink_paths" {
    run_xfail_test "tests/XFAIL/os_symlink_paths"
}

@test "XFAIL: os_symlink_paths_goroutines" {
    run_xfail_test "tests/XFAIL/os_symlink_paths_goroutines"
}

@test "XFAIL: os_tempdir" {
    run_xfail_test "tests/XFAIL/os_tempdir"
}

@test "XFAIL: os_tempdir_goroutines" {
    run_xfail_test "tests/XFAIL/os_tempdir_goroutines"
}

@test "XFAIL: os_truncate_paths" {
    run_xfail_test "tests/XFAIL/os_truncate_paths"
}

@test "XFAIL: os_truncate_paths_goroutines" {
    run_xfail_test "tests/XFAIL/os_truncate_paths_goroutines"
}

@test "XFAIL: os_user_cache_dir" {
    run_xfail_test "tests/XFAIL/os_user_cache_dir"
}

@test "XFAIL: os_user_cache_dir_goroutines" {
    run_xfail_test "tests/XFAIL/os_user_cache_dir_goroutines"
}

@test "XFAIL: os_user_config_dir" {
    run_xfail_test "tests/XFAIL/os_user_config_dir"
}

@test "XFAIL: os_user_config_dir_goroutines" {
    run_xfail_test "tests/XFAIL/os_user_config_dir_goroutines"
}

@test "XFAIL: os_user_home_dir" {
    run_xfail_test "tests/XFAIL/os_user_home_dir"
}

@test "XFAIL: os_user_home_dir_goroutines" {
    run_xfail_test "tests/XFAIL/os_user_home_dir_goroutines"
}

@test "XFAIL: package_variables_and_the_locals_that_hide_them" {
    run_xfail_test "tests/XFAIL/package_variables_and_the_locals_that_hide_them"
}

@test "XFAIL: packages_in_folders_named_alike" {
    run_xfail_test "tests/XFAIL/packages_in_folders_named_alike"
}

@test "XFAIL: packages_named_alike" {
    run_xfail_test "tests/XFAIL/packages_named_alike"
}

@test "XFAIL: packages_of_another_module_start_in_go_s_order" {
    run_xfail_test "tests/XFAIL/packages_of_another_module_start_in_go_s_order"
}

@test "XFAIL: packages_start_in_go_s_order" {
    run_xfail_test "tests/XFAIL/packages_start_in_go_s_order"
}

@test "XFAIL: panic_any_cross_package" {
    run_xfail_test "tests/XFAIL/panic_any_cross_package"
}

@test "XFAIL: panic_any_dynamic_payload" {
    run_xfail_test "tests/XFAIL/panic_any_dynamic_payload"
}

@test "XFAIL: panic_any_dynamic_payload_goroutines" {
    run_xfail_test "tests/XFAIL/panic_any_dynamic_payload_goroutines"
}

@test "XFAIL: panic_nil_recovers_panic_nil_error" {
    run_xfail_test "tests/XFAIL/panic_nil_recovers_panic_nil_error"
}

@test "XFAIL: panic_prints_every_kind_of_value" {
    run_xfail_test "tests/XFAIL/panic_prints_every_kind_of_value"
}

@test "XFAIL: panic_prints_values_with_methods_and_nested_panics" {
    run_xfail_test "tests/XFAIL/panic_prints_values_with_methods_and_nested_panics"
}

@test "XFAIL: panicking_goroutine_wakes_main" {
    run_xfail_test "tests/XFAIL/panicking_goroutine_wakes_main"
}

@test "XFAIL: panics_part_way_through_statements" {
    run_xfail_test "tests/XFAIL/panics_part_way_through_statements"
}

@test "XFAIL: panics_print_the_panics_they_interrupt" {
    run_xfail_test "tests/XFAIL/panics_print_the_panics_they_interrupt"
}

@test "XFAIL: paths_go_on_through_map_elements" {
    run_xfail_test "tests/XFAIL/paths_go_on_through_map_elements"
}

@test "XFAIL: paths_go_on_to_arrays_behind_map_elements" {
    run_xfail_test "tests/XFAIL/paths_go_on_to_arrays_behind_map_elements"
}

@test "XFAIL: pointer_free_values_keep_nothing_alive" {
    run_xfail_test "tests/XFAIL/pointer_free_values_keep_nothing_alive"
}

@test "XFAIL: pointer_nil_keeps_alias" {
    run_xfail_test "tests/XFAIL/pointer_nil_keeps_alias"
}

@test "XFAIL: pointer_nil_keeps_alias_goroutines" {
    run_xfail_test "tests/XFAIL/pointer_nil_keeps_alias_goroutines"
}

@test "XFAIL: printed_stacks_have_every_frame_go_prints" {
    run_xfail_test "tests/XFAIL/printed_stacks_have_every_frame_go_prints"
}

@test "XFAIL: println_of_type_parameters" {
    run_xfail_test "tests/XFAIL/println_of_type_parameters"
}

@test "XFAIL: prints_deferred_and_in_goroutines" {
    run_xfail_test "tests/XFAIL/prints_deferred_and_in_goroutines"
}

@test "XFAIL: prints_that_types_settle" {
    run_xfail_test "tests/XFAIL/prints_that_types_settle"
}

@test "XFAIL: prints_through_a_replaced_stdout" {
    run_xfail_test "tests/XFAIL/prints_through_a_replaced_stdout"
}

@test "XFAIL: prints_wait_for_a_slow_reader" {
    run_xfail_test "tests/XFAIL/prints_wait_for_a_slow_reader"
}

@test "XFAIL: prints_with_a_huge_precision" {
    run_xfail_test "tests/XFAIL/prints_with_a_huge_precision"
}

@test "XFAIL: programs_and_their_children_see_only_the_variables_they_are_given" {
    run_xfail_test "tests/XFAIL/programs_and_their_children_see_only_the_variables_they_are_given"
}

@test "XFAIL: promoted_fields_in_composite_literals" {
    run_xfail_test "tests/XFAIL/promoted_fields_in_composite_literals"
}

@test "XFAIL: promoted_nil_receiver_error_goroutines" {
    run_xfail_test "tests/XFAIL/promoted_nil_receiver_error_goroutines"
}

@test "XFAIL: random_panics_and_recovers" {
    run_xfail_test "tests/XFAIL/random_panics_and_recovers"
}

@test "XFAIL: range_assigns_key_and_value_in_parallel" {
    run_xfail_test "tests/XFAIL/range_assigns_key_and_value_in_parallel"
}

@test "XFAIL: range_function_targets_before_the_check" {
    run_xfail_test "tests/XFAIL/range_function_targets_before_the_check"
}

@test "XFAIL: range_functions_misused" {
    run_xfail_test "tests/XFAIL/range_functions_misused"
}

@test "XFAIL: raw_memory_viewed_as_a_huge_array" {
    run_xfail_test "tests/XFAIL/raw_memory_viewed_as_a_huge_array"
}

@test "XFAIL: realistic_file_tree_csv_gzip_and_pipes" {
    run_xfail_test "tests/XFAIL/realistic_file_tree_csv_gzip_and_pipes"
}

@test "XFAIL: realistic_flags_json_stream_url_html_template" {
    run_xfail_test "tests/XFAIL/realistic_flags_json_stream_url_html_template"
}

@test "XFAIL: realistic_inventory_errors_json_tabwriter" {
    run_xfail_test "tests/XFAIL/realistic_inventory_errors_json_tabwriter"
}

@test "XFAIL: realistic_log_regexp_template_unicode" {
    run_xfail_test "tests/XFAIL/realistic_log_regexp_template_unicode"
}

@test "XFAIL: recover_only_in_direct_deferred_calls" {
    run_xfail_test "tests/XFAIL/recover_only_in_direct_deferred_calls"
}

@test "XFAIL: recover_through_deferred_func_values" {
    run_xfail_test "tests/XFAIL/recover_through_deferred_func_values"
}

@test "XFAIL: recover_works_when_a_goroutine_changes_threads" {
    run_xfail_test "tests/XFAIL/recover_works_when_a_goroutine_changes_threads"
}

@test "XFAIL: recoveries_from_faults_while_others_collect" {
    run_xfail_test "tests/XFAIL/recoveries_from_faults_while_others_collect"
}

@test "XFAIL: recoveries_return_to_every_kind_of_deferring_function" {
    run_xfail_test "tests/XFAIL/recoveries_return_to_every_kind_of_deferring_function"
}

@test "XFAIL: reflect_append_of_empty_structs" {
    run_xfail_test "tests/XFAIL/reflect_append_of_empty_structs"
}

@test "XFAIL: reflect_call_and_make_func" {
    run_xfail_test "tests/XFAIL/reflect_call_and_make_func"
}

@test "XFAIL: reflect_func_types_of_methods" {
    run_xfail_test "tests/XFAIL/reflect_func_types_of_methods"
}

@test "XFAIL: reflect_function_types_with_methods" {
    run_xfail_test "tests/XFAIL/reflect_function_types_with_methods"
}

@test "XFAIL: reflect_lists_every_method_of_library_types" {
    run_xfail_test "tests/XFAIL/reflect_lists_every_method_of_library_types"
}

@test "XFAIL: reflect_method_expressions" {
    run_xfail_test "tests/XFAIL/reflect_method_expressions"
}

@test "XFAIL: reflect_method_values_and_iteration" {
    run_xfail_test "tests/XFAIL/reflect_method_values_and_iteration"
}

@test "XFAIL: reflect_methods_of_runtime_interfaces" {
    run_xfail_test "tests/XFAIL/reflect_methods_of_runtime_interfaces"
}

@test "XFAIL: reflect_name_of_error" {
    run_xfail_test "tests/XFAIL/reflect_name_of_error"
}

@test "XFAIL: reflect_reads_receivers_and_methods_as_go" {
    run_xfail_test "tests/XFAIL/reflect_reads_receivers_and_methods_as_go"
}

@test "XFAIL: reflect_select_and_channels" {
    run_xfail_test "tests/XFAIL/reflect_select_and_channels"
}

@test "XFAIL: reflect_type_methods" {
    run_xfail_test "tests/XFAIL/reflect_type_methods"
}

@test "XFAIL: reflect_types_in_generic_functions" {
    run_xfail_test "tests/XFAIL/reflect_types_in_generic_functions"
}

@test "XFAIL: reflect_value_clear" {
    run_xfail_test "tests/XFAIL/reflect_value_clear"
}

@test "XFAIL: reflect_value_convert" {
    run_xfail_test "tests/XFAIL/reflect_value_convert"
}

@test "XFAIL: reserved_prefix_string_literal" {
    run_xfail_test "tests/XFAIL/reserved_prefix_string_literal"
}

@test "XFAIL: reserved_prefix_string_literal_goroutines" {
    run_xfail_test "tests/XFAIL/reserved_prefix_string_literal_goroutines"
}

@test "XFAIL: results_read_after_the_return" {
    run_xfail_test "tests/XFAIL/results_read_after_the_return"
}

@test "XFAIL: results_returned_in_their_own_place" {
    run_xfail_test "tests/XFAIL/results_returned_in_their_own_place"
}

@test "XFAIL: returns_from_ranges_over_functions_set_results_first" {
    run_xfail_test "tests/XFAIL/returns_from_ranges_over_functions_set_results_first"
}

@test "XFAIL: runtime_calls_answer_at_the_edges" {
    run_xfail_test "tests/XFAIL/runtime_calls_answer_at_the_edges"
}

@test "XFAIL: runtime_coverage_without_cover" {
    run_xfail_test "tests/XFAIL/runtime_coverage_without_cover"
}

@test "XFAIL: runtime_error_messages_from_recover" {
    run_xfail_test "tests/XFAIL/runtime_error_messages_from_recover"
}

@test "XFAIL: runtime_error_types_and_pinner" {
    run_xfail_test "tests/XFAIL/runtime_error_types_and_pinner"
}

@test "XFAIL: runtime_metrics_read" {
    run_xfail_test "tests/XFAIL/runtime_metrics_read"
}

@test "XFAIL: runtime_panics_let_go_of_their_locks" {
    run_xfail_test "tests/XFAIL/runtime_panics_let_go_of_their_locks"
}

@test "XFAIL: runtime_structs_have_their_fields" {
    run_xfail_test "tests/XFAIL/runtime_structs_have_their_fields"
}

@test "XFAIL: runtime_types_have_gos_methods" {
    run_xfail_test "tests/XFAIL/runtime_types_have_gos_methods"
}

@test "XFAIL: select_leaves_other_queues_in_constant_time" {
    run_xfail_test "tests/XFAIL/select_leaves_other_queues_in_constant_time"
}

@test "XFAIL: self_referring_generic_types" {
    run_xfail_test "tests/XFAIL/self_referring_generic_types"
}

@test "XFAIL: several_goroutines_start_programs" {
    run_xfail_test "tests/XFAIL/several_goroutines_start_programs"
}

@test "XFAIL: shift_counts_untyped_constants" {
    run_xfail_test "tests/XFAIL/shift_counts_untyped_constants"
}

@test "XFAIL: signal_masks_stay_the_program_s_own" {
    run_xfail_test "tests/XFAIL/signal_masks_stay_the_program_s_own"
}

@test "XFAIL: signals_do_what_go_s_runtime_does_with_them" {
    run_xfail_test "tests/XFAIL/signals_do_what_go_s_runtime_does_with_them"
}

@test "XFAIL: similar_statements_report_their_own_lines" {
    run_xfail_test "tests/XFAIL/similar_statements_report_their_own_lines"
}

@test "XFAIL: slicing_to_the_end_keeps_the_base" {
    run_xfail_test "tests/XFAIL/slicing_to_the_end_keeps_the_base"
}

@test "XFAIL: source_stdlib_exec_look_path" {
    run_xfail_test "tests/XFAIL/source_stdlib_exec_look_path"
}

@test "XFAIL: source_stdlib_io_fs_os_stat" {
    run_xfail_test "tests/XFAIL/source_stdlib_io_fs_os_stat"
}

@test "XFAIL: source_stdlib_os_file_readcloser_assignment" {
    run_xfail_test "tests/XFAIL/source_stdlib_os_file_readcloser_assignment"
}

@test "XFAIL: source_stdlib_os_open_path_error" {
    run_xfail_test "tests/XFAIL/source_stdlib_os_open_path_error"
}

@test "XFAIL: source_stdlib_utf8_invalid_string" {
    run_xfail_test "tests/XFAIL/source_stdlib_utf8_invalid_string"
}

@test "XFAIL: stacks_through_library_callbacks" {
    run_xfail_test "tests/XFAIL/stacks_through_library_callbacks"
}

@test "XFAIL: statements_that_need_names_of_their_own" {
    run_xfail_test "tests/XFAIL/statements_that_need_names_of_their_own"
}

@test "XFAIL: stopped_timers_do_not_hold_off_deadlock" {
    run_xfail_test "tests/XFAIL/stopped_timers_do_not_hold_off_deadlock"
}

@test "XFAIL: stores_and_panics_keep_their_order" {
    run_xfail_test "tests/XFAIL/stores_and_panics_keep_their_order"
}

@test "XFAIL: string_map_keys_compare_by_bytes" {
    run_xfail_test "tests/XFAIL/string_map_keys_compare_by_bytes"
}

@test "XFAIL: struct_core_types_build_and_convert" {
    run_xfail_test "tests/XFAIL/struct_core_types_build_and_convert"
}

@test "XFAIL: struct_literals_before_a_block" {
    run_xfail_test "tests/XFAIL/struct_literals_before_a_block"
}

@test "XFAIL: struct_tags_of_any_bytes" {
    run_xfail_test "tests/XFAIL/struct_tags_of_any_bytes"
}

@test "XFAIL: structs_made_by_reflect_have_their_fields_methods" {
    run_xfail_test "tests/XFAIL/structs_made_by_reflect_have_their_fields_methods"
}

@test "XFAIL: switch_compares_narrowed_channels" {
    run_xfail_test "tests/XFAIL/switch_compares_narrowed_channels"
}

@test "XFAIL: sync_map_range_sees_changes" {
    run_xfail_test "tests/XFAIL/sync_map_range_sees_changes"
}

@test "XFAIL: sync_map_ranges_over_live_entries" {
    run_xfail_test "tests/XFAIL/sync_map_ranges_over_live_entries"
}

@test "XFAIL: synctest_bubbles" {
    run_xfail_test "tests/XFAIL/synctest_bubbles"
}

@test "XFAIL: synctest_timer_channels" {
    run_xfail_test "tests/XFAIL/synctest_timer_channels"
}

@test "XFAIL: system_calls_return_whole_results" {
    run_xfail_test "tests/XFAIL/system_calls_return_whole_results"
}

@test "XFAIL: targets_read_what_earlier_targets_store" {
    run_xfail_test "tests/XFAIL/targets_read_what_earlier_targets_store"
}

@test "XFAIL: tcp_echo_deadlines_and_pipes" {
    run_xfail_test "tests/XFAIL/tcp_echo_deadlines_and_pipes"
}

@test "XFAIL: temporaries_beside_results_of_their_names" {
    run_xfail_test "tests/XFAIL/temporaries_beside_results_of_their_names"
}

@test "XFAIL: text_in_every_place" {
    run_xfail_test "tests/XFAIL/text_in_every_place"
}

@test "XFAIL: text_template_execute" {
    run_xfail_test "tests/XFAIL/text_template_execute"
}

@test "XFAIL: text_with_unseen_characters" {
    run_xfail_test "tests/XFAIL/text_with_unseen_characters"
}

@test "XFAIL: thousands_of_goroutines_wait_at_once" {
    run_xfail_test "tests/XFAIL/thousands_of_goroutines_wait_at_once"
}

@test "XFAIL: threads_end_while_the_collector_runs" {
    run_xfail_test "tests/XFAIL/threads_end_while_the_collector_runs"
}

@test "XFAIL: time_zones_from_embedded_tzdata" {
    run_xfail_test "tests/XFAIL/time_zones_from_embedded_tzdata"
}

@test "XFAIL: timers_forget_their_old_deadlines" {
    run_xfail_test "tests/XFAIL/timers_forget_their_old_deadlines"
}

@test "XFAIL: too_many_threads_end_the_program" {
    run_xfail_test "tests/XFAIL/too_many_threads_end_the_program"
}

@test "XFAIL: traces_name_a_goroutine_s_labels" {
    run_xfail_test "tests/XFAIL/traces_name_a_goroutine_s_labels"
}

@test "XFAIL: type_aliases_with_type_parameters" {
    run_xfail_test "tests/XFAIL/type_aliases_with_type_parameters"
}

@test "XFAIL: type_arguments_named_by_import_path" {
    run_xfail_test "tests/XFAIL/type_arguments_named_by_import_path"
}

@test "XFAIL: type_assertion_missing_unexported_method" {
    run_xfail_test "tests/XFAIL/type_assertion_missing_unexported_method"
}

@test "XFAIL: type_parameters_hidden_by_local_types" {
    run_xfail_test "tests/XFAIL/type_parameters_hidden_by_local_types"
}

@test "XFAIL: typed_nil_error_panic_recovery_goroutines" {
    run_xfail_test "tests/XFAIL/typed_nil_error_panic_recovery_goroutines"
}

@test "XFAIL: types_declared_in_generic_functions" {
    run_xfail_test "tests/XFAIL/types_declared_in_generic_functions"
}

@test "XFAIL: types_defined_from_the_runtimes_structs" {
    run_xfail_test "tests/XFAIL/types_defined_from_the_runtimes_structs"
}

@test "XFAIL: types_left_off_declarations" {
    run_xfail_test "tests/XFAIL/types_left_off_declarations"
}

@test "XFAIL: types_made_by_reflect" {
    run_xfail_test "tests/XFAIL/types_made_by_reflect"
}

@test "XFAIL: types_named_like_the_runtime_s_own" {
    run_xfail_test "tests/XFAIL/types_named_like_the_runtime_s_own"
}

@test "XFAIL: udp_unix_sockets_and_crypto" {
    run_xfail_test "tests/XFAIL/udp_unix_sockets_and_crypto"
}

@test "XFAIL: uintptr_is_not_uint" {
    run_xfail_test "tests/XFAIL/uintptr_is_not_uint"
}

@test "XFAIL: unaligned_words_read_and_write" {
    run_xfail_test "tests/XFAIL/unaligned_words_read_and_write"
}

@test "XFAIL: unexported_methods_of_one_name" {
    run_xfail_test "tests/XFAIL/unexported_methods_of_one_name"
}

@test "XFAIL: unexported_names_belong_to_their_package" {
    run_xfail_test "tests/XFAIL/unexported_names_belong_to_their_package"
}

@test "XFAIL: unique_handles" {
    run_xfail_test "tests/XFAIL/unique_handles"
}

@test "XFAIL: unnamed_generic_interfaces_cross_calls" {
    run_xfail_test "tests/XFAIL/unnamed_generic_interfaces_cross_calls"
}

@test "XFAIL: unnamed_interface_fields_of_other_packages" {
    run_xfail_test "tests/XFAIL/unnamed_interface_fields_of_other_packages"
}

@test "XFAIL: unnamed_interface_types" {
    run_xfail_test "tests/XFAIL/unnamed_interface_types"
}

@test "XFAIL: unnamed_struct_promoted_methods" {
    run_xfail_test "tests/XFAIL/unnamed_struct_promoted_methods"
}

@test "XFAIL: unnamed_structs_embed_generic_types" {
    run_xfail_test "tests/XFAIL/unnamed_structs_embed_generic_types"
}

@test "XFAIL: unnamed_types_hold_types_with_files_per_system" {
    run_xfail_test "tests/XFAIL/unnamed_types_hold_types_with_files_per_system"
}

@test "XFAIL: unnamed_types_shared_by_packages" {
    run_xfail_test "tests/XFAIL/unnamed_types_shared_by_packages"
}

@test "XFAIL: unsafe_array_viewed_as_another_array_type" {
    run_xfail_test "tests/XFAIL/unsafe_array_viewed_as_another_array_type"
}

@test "XFAIL: unsafe_pointer_ops" {
    run_xfail_test "tests/XFAIL/unsafe_pointer_ops"
}

@test "XFAIL: unsafe_slice_and_string_checks" {
    run_xfail_test "tests/XFAIL/unsafe_slice_and_string_checks"
}

@test "XFAIL: unsafe_string_shares_its_bytes" {
    run_xfail_test "tests/XFAIL/unsafe_string_shares_its_bytes"
}

@test "XFAIL: unsigned_indexes_past_the_largest_int" {
    run_xfail_test "tests/XFAIL/unsigned_indexes_past_the_largest_int"
}

@test "XFAIL: unstopped_pulls_hold_no_threads" {
    run_xfail_test "tests/XFAIL/unstopped_pulls_hold_no_threads"
}

@test "XFAIL: updates_of_elements_by_literal_indexes" {
    run_xfail_test "tests/XFAIL/updates_of_elements_by_literal_indexes"
}

@test "XFAIL: value_method_through_nil_pointer" {
    run_xfail_test "tests/XFAIL/value_method_through_nil_pointer"
}

@test "XFAIL: variables_assigned_after_their_declaration" {
    run_xfail_test "tests/XFAIL/variables_assigned_after_their_declaration"
}

@test "XFAIL: variables_declared_after_a_goto_label" {
    run_xfail_test "tests/XFAIL/variables_declared_after_a_goto_label"
}

@test "XFAIL: variadic_function_types" {
    run_xfail_test "tests/XFAIL/variadic_function_types"
}

@test "XFAIL: waiting_for_a_finalizer_is_not_a_deadlock" {
    run_xfail_test "tests/XFAIL/waiting_for_a_finalizer_is_not_a_deadlock"
}

@test "XFAIL: weak_pointers" {
    run_xfail_test "tests/XFAIL/weak_pointers"
}

@test "XFAIL: yield_functions_of_named_types" {
    run_xfail_test "tests/XFAIL/yield_functions_of_named_types"
}

@test "XFAIL: zero_of_every_type" {
    run_xfail_test "tests/XFAIL/zero_of_every_type"
}
# END GENERATED TESTS
