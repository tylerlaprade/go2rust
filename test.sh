#!/bin/bash

# Centralized cleanup so the lock and the shard dir share one EXIT trap.
LOCK_DIR=""
SHARD_DIR=""
TEMP_FILE=""
BUILT_TEST_BINARY_DIR=""
TEST_GOCACHE_DIR=""
_test_sh_cleanup() {
    [[ -n "$LOCK_DIR" ]] && rm -rf "$LOCK_DIR"
    [[ -n "$SHARD_DIR" ]] && rm -rf "$SHARD_DIR"
    [[ -n "$TEMP_FILE" ]] && rm -f "$TEMP_FILE"
    [[ -n "$BUILT_TEST_BINARY_DIR" ]] && rm -rf "$BUILT_TEST_BINARY_DIR"
    [[ -n "$TEST_GOCACHE_DIR" ]] && rm -rf "$TEST_GOCACHE_DIR"
}
trap _test_sh_cleanup EXIT
SCRIPT_DIR=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)

# Parse command line arguments before acquiring the test lock or rewriting
# tests.bats. Read-only exits such as --help should not dirty the repo or wait
# behind a running fixture suite.
VERBOSE=false
JOBS=""
JOBS_REASON=""
TIMEOUT="15s"
HELP=false
LOW_MEMORY="${GO2RUST_LOW_MEMORY:-0}"
TRANSPILE_ONLY=false
RUN_SHARD=""
TEST_NAMES=()

i=1
skip_next=false
for arg in "$@"; do
    if [[ "$skip_next" = true ]]; then
        skip_next=false
        i=$((i+1))
        continue
    fi

    case $arg in
        -h|--help)
            HELP=true
            ;;
        -v|--verbose)
            VERBOSE=true
            ;;
        --low-memory)
            LOW_MEMORY=1
            ;;
        --transpile-only)
            TRANSPILE_ONLY=true
            ;;
        --shard)
            eval "RUN_SHARD=\${$((i+1))}"
            skip_next=true
            ;;
        --shard=*)
            RUN_SHARD="${arg#--shard=}"
            ;;
        -n|--jobs)
            # Next argument should be the number
            eval "JOBS=\${$((i+1))}"
            skip_next=true
            ;;
        -n*)
            # -n4 format
            JOBS="${arg#-n}"
            ;;
        --jobs=*)
            # --jobs=4 format
            JOBS="${arg#--jobs=}"
            ;;
        -t|--timeout)
            # Next argument should be the timeout
            eval "TIMEOUT=\${$((i+1))}"
            skip_next=true
            ;;
        -t*)
            # -t30s format
            TIMEOUT="${arg#-t}"
            ;;
        --timeout=*)
            # --timeout=30s format
            TIMEOUT="${arg#--timeout=}"
            ;;
        -*)
            echo "Unknown option: $arg"
            exit 1
            ;;
        *)
            # Not a flag, assume it's a test name
            if [[ ! "$arg" =~ ^[A-Za-z0-9_-]+$ ]]; then
                echo "Invalid test name: $arg (expected a fixture directory name)"
                exit 1
            fi
            TEST_NAMES+=("$arg")
            ;;
    esac
    i=$((i+1))
done

# Show help if requested
if [[ "$HELP" = true ]]; then
    echo ""
    echo "Usage: $0 [options] [test_names...]"
    echo ""
    echo "Options:"
    echo "  -v, --verbose      Show XFAIL tests in output"
    echo "  -n, --jobs N       Number of parallel jobs (default: auto-detect from CPU and memory)"
    echo "  -t, --timeout TIME Timeout for each run of a test's program (default: 15s)"
    echo "  --low-memory       Run one fixture at a time"
    echo "  --transpile-only   Run Go and transpilation steps, then skip Cargo build/run"
    echo "  --shard I/N        Run every Nth registered test, starting with the Ith, counted from 0"
    echo "  -h, --help         Show this help message"
    echo ""
    echo "Environment:"
    echo "  GO2RUST_TEST_CARGO_TARGET_DIR  Reuse a Cargo target dir instead of per-test temp targets"
    echo "  GO2RUST_TEST_MIN_AVAILABLE_MEM_MB  Minimum available memory before Cargo fixture work (default: 1024; 0 disables)"
    echo "  GO2RUST_TEST_TRANSPILE_ONLY_MIN_AVAILABLE_MEM_MB"
    echo "                                Minimum available memory before transpile-only fixture work (default: 256; 0 disables)"
    echo "  GO2RUST_TEST_SKIP_PRESSURE_GUARD   Set to 1 to bypass the available-memory guard"
    echo ""
    echo "Arguments:"
    echo "  test_names         Specific tests to run (default: all tests)"
    echo ""
    echo "Examples:"
    echo "  $0                  # Run all tests"
    echo "  $0 hello_world      # Run specific test"
    echo "  $0 -v methods_basic # Run specific test with verbose output"
    echo "  $0 -n 1 foo bar     # Run multiple tests sequentially"
    exit 0
fi

enforce_fixture_memory_floor() {
    local min_var="${1:-GO2RUST_TEST_MIN_AVAILABLE_MEM_MB}"
    local default_min_mb="${2:-1024}"
    local work_label="${3:-fixture Cargo work}"
    "$SCRIPT_DIR/pressure_guard.sh" \
        --min-env "$min_var" \
        --default-min-mb "$default_min_mb" \
        --skip-env GO2RUST_TEST_SKIP_PRESSURE_GUARD \
        --label "$work_label" \
        --hint "Run ./cleanup.sh --pressure --quick to inspect current pressure, or set GO2RUST_TEST_SKIP_PRESSURE_GUARD=1 to force the run." || exit $?
}

if [[ "$TRANSPILE_ONLY" = true ]]; then
    enforce_fixture_memory_floor GO2RUST_TEST_TRANSPILE_ONLY_MIN_AVAILABLE_MEM_MB 256 "transpile-only fixture work"
    PRESSURE_RUN_MIN_ENV=GO2RUST_TEST_TRANSPILE_ONLY_MIN_AVAILABLE_MEM_MB
    PRESSURE_RUN_DEFAULT_MIN_MB=256
    PRESSURE_RUN_LABEL="transpile-only fixture work"
else
    enforce_fixture_memory_floor GO2RUST_TEST_MIN_AVAILABLE_MEM_MB 1024 "fixture Cargo work"
    PRESSURE_RUN_MIN_ENV=GO2RUST_TEST_MIN_AVAILABLE_MEM_MB
    PRESSURE_RUN_DEFAULT_MIN_MB=1024
    PRESSURE_RUN_LABEL="fixture Cargo work"
fi

run_with_pressure_monitor() {
    "$SCRIPT_DIR/pressure_run.sh" \
        --min-env "$PRESSURE_RUN_MIN_ENV" \
        --default-min-mb "$PRESSURE_RUN_DEFAULT_MIN_MB" \
        --skip-env GO2RUST_TEST_SKIP_PRESSURE_GUARD \
        --label "$PRESSURE_RUN_LABEL" \
        -- "$@"
}

# Single-instance lock. Concurrent ./test.sh runs would corrupt the in-place
# tests.bats rewrite below and the startup sweep would clobber active per-test
# workspaces. mkdir is atomic. The lock dir name avoids the 'go2rust-test.*'
# prefix so the sweep glob below can't match it.
LOCK_DIR="${TMPDIR:-/tmp}/go2rust-test-sh.lock"
if ! mkdir "$LOCK_DIR" 2>/dev/null; then
    holder=""
    [[ -r "$LOCK_DIR/pid" ]] && holder=$(cat "$LOCK_DIR/pid" 2>/dev/null)
    if [[ -n "$holder" ]] && kill -0 "$holder" 2>/dev/null; then
        echo "Error: another ./test.sh is running (pid $holder). Wait for it to finish or kill it." >&2
        LOCK_DIR=""
        exit 1
    fi
    # Stale lock from a prior run that didn't release (SIGKILL/OOM).
    rm -rf "$LOCK_DIR"
    if ! mkdir "$LOCK_DIR" 2>/dev/null; then
        echo "Error: failed to acquire $LOCK_DIR" >&2
        LOCK_DIR=""
        exit 1
    fi
fi
echo $$ > "$LOCK_DIR/pid"

cleanup_stale_test_artifacts() {
    [[ "${GO2RUST_TEST_CLEAN_STALE:-1}" = "0" ]] && return
    "$SCRIPT_DIR/cleanup.sh" --age-minutes "${GO2RUST_TEST_CLEAN_AGE_MINUTES:-60}" --keep-repo-artifacts >/dev/null
}

# Generate test cases and update the GENERATED TESTS section in tests.bats

generate_tests() {
    local LC_COLLATE=C
    local dir prefix runner separator=""
    for dir in tests/* tests/XFAIL/*; do
        [[ -f "$dir/main.go" ]] || continue
        if [[ "$dir" == tests/XFAIL/* ]]; then
            prefix="XFAIL: "
            runner=run_xfail_test
        else
            prefix=""
            runner=run_test
        fi
        printf '%s@test "%s%s" {\n    %s "%s"\n}\n' "$separator" "$prefix" "${dir##*/}" "$runner" "$dir" || return 1
        separator=$'\n'
    done
}

update_generated_tests() {
    local generated_test_count
    TEMP_FILE=$(mktemp "${TMPDIR:-/tmp}/go2rust-tests-list.XXXXXX") || exit 1
    generate_tests > "$TEMP_FILE" || exit 1
    awk -v tests="$TEMP_FILE" '
        /^# BEGIN GENERATED TESTS/ {
            print
            while ((getline line < tests) > 0) {
                print line
            }
            close(tests)
            skip = 1
            next
        }
        /^# END GENERATED TESTS/ {
            skip = 0
        }
        !skip
    ' tests.bats > tests.bats.new || exit 1
    mv tests.bats.new tests.bats || exit 1
    rm -f "$TEMP_FILE"
    TEMP_FILE=""
    generated_test_count=$(grep -c '^@test' tests.bats)
    echo "Updated tests.bats with $generated_test_count tests"
}

registered_xfails=(tests/XFAIL/*/main.go)
update_generated_tests

# Run tests
if ! command -v bats >/dev/null 2>&1; then
    echo "Error: bats is not installed"
    echo "Install with: brew install bats-core"
    exit 1
fi

# Check if we're running specific XFAIL tests
SHOW_XFAIL_ERRORS=false
if [[ ${#TEST_NAMES[@]} -gt 0 ]]; then
    # Check if any of the requested tests are XFAIL
    for test_name in "${TEST_NAMES[@]}"; do
        if [[ -d "tests/XFAIL/$test_name" ]]; then
            SHOW_XFAIL_ERRORS=true
            break
        fi
    done
fi

# Export for use in tests.bats
export SHOW_XFAIL_ERRORS

# Sweep stale per-test workspaces left over from prior runs killed via SIGKILL
# (OOM, kill -9, etc.) — SIGKILL bypasses the run_test EXIT trap.
cleanup_stale_test_artifacts

# Fixture-level parallelism controls suite throughput. Keep each nested Cargo
# invocation low-memory by default so parallel fixtures do not multiply rustc
# worker pools.
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-1}"
export CARGO_INCREMENTAL="${CARGO_INCREMENTAL:-0}"
export CARGO_PROFILE_DEV_DEBUG="${CARGO_PROFILE_DEV_DEBUG:-0}"
export CARGO_PROFILE_DEV_INCREMENTAL="${CARGO_PROFILE_DEV_INCREMENTAL:-false}"
export RUSTFLAGS="${RUSTFLAGS:--Awarnings -C debuginfo=0}"
export GO2RUST_CARGO_OFFLINE_ARGS=""
case "${GO2RUST_CARGO_OFFLINE:-auto}" in
    1|true|yes)
        GO2RUST_CARGO_OFFLINE_ARGS="--offline"
        ;;
    0|false|no)
        ;;
    auto|"")
        cargo_home="${CARGO_HOME:-$HOME/.cargo}"
        if compgen -G "$cargo_home/registry/index/*" >/dev/null; then
            GO2RUST_CARGO_OFFLINE_ARGS="--offline"
        fi
        ;;
    *)
        echo "error: GO2RUST_CARGO_OFFLINE must be auto, 1, or 0" >&2
        exit 2
        ;;
esac
export GO2RUST_CARGO_OFFLINE_ARGS

if [[ "$LOW_MEMORY" =~ ^(1|true|TRUE|yes|YES)$ ]]; then
    JOBS=1
    JOBS_REASON="low-memory mode"
fi

if [[ -z "${GOCACHE:-}" ]]; then
    TEST_GOCACHE_DIR=$(mktemp -d "${TMPDIR:-/tmp}/go2rust-go-cache.XXXXXX")
    echo "$$" > "$TEST_GOCACHE_DIR/go2rust-test.pid"
    export GOCACHE="$TEST_GOCACHE_DIR"
fi

if [[ "$TRANSPILE_ONLY" = true ]]; then
    export GO2RUST_TEST_TRANSPILE_ONLY=1
fi

# Build the transpiler once before running the suite. Bats parallelism is
# file-level, so sharded runs would otherwise race multiple setup_file builds
# against the same ./go2rust output path. GO2RUST_TEST_BINARY lets the same
# suite validate a self-transpiled Rust binary without changing test behavior.
if [[ -n "${GO2RUST_TEST_BINARY:-}" ]]; then
    case "$GO2RUST_TEST_BINARY" in
        /*) ;;
        *) GO2RUST_TEST_BINARY="$(pwd)/$GO2RUST_TEST_BINARY" ;;
    esac
    if [[ ! -x "$GO2RUST_TEST_BINARY" ]]; then
        echo "Error: GO2RUST_TEST_BINARY is not executable: $GO2RUST_TEST_BINARY"
        exit 1
    fi
    export GO2RUST_TEST_BINARY
else
    BUILT_TEST_BINARY_DIR=$(mktemp -d "${TMPDIR:-/tmp}/go2rust-test-binary.XXXXXX")
    echo "$$" > "$BUILT_TEST_BINARY_DIR/go2rust-test.pid"
    BUILT_TEST_BINARY="$BUILT_TEST_BINARY_DIR/go2rust"
    run_with_pressure_monitor go build -o "$BUILT_TEST_BINARY" ./go
    chmod +x "$BUILT_TEST_BINARY"
    GO2RUST_TEST_BINARY="$BUILT_TEST_BINARY"
    export GO2RUST_TEST_BINARY
fi
export GO2RUST_TEST_BINARY_READY=1

# Set default job count if not specified
if [[ -z "$JOBS" ]]; then
    # Detect CPU cores but leave some headroom for Rust's memory usage
    CORES=$(sysctl -n hw.ncpu 2>/dev/null || nproc 2>/dev/null || echo 4)
    # Use 75% of cores (minimum 2) to avoid memory pressure from Rust compilation
    JOBS=$(( CORES * 3 / 4 ))
    [[ "$JOBS" -lt 2 ]] && JOBS=2

    MEM_BYTES=$(sysctl -n hw.memsize 2>/dev/null || awk '/MemTotal/ { printf "%.0f\n", $2 * 1024 }' /proc/meminfo 2>/dev/null || echo 0)
    MEMORY_PER_JOB_GB="${GO2RUST_TEST_MEMORY_PER_JOB_GB:-4}"
    [[ "$MEM_BYTES" =~ ^[0-9]+$ ]] || MEM_BYTES=0
    [[ "$MEMORY_PER_JOB_GB" =~ ^[0-9]+$ ]] || MEMORY_PER_JOB_GB=0
    if [[ "$MEMORY_PER_JOB_GB" -gt 0 ]]; then
        BYTES_PER_JOB=$(( MEMORY_PER_JOB_GB * 1024 * 1024 * 1024 ))
        if [[ "$MEM_BYTES" -gt 0 ]]; then
            MEM_JOBS=$(( MEM_BYTES / BYTES_PER_JOB ))
            [[ "$MEM_JOBS" -lt 1 ]] && MEM_JOBS=1
            if [[ "$JOBS" -gt "$MEM_JOBS" ]]; then
                JOBS=$MEM_JOBS
                JOBS_REASON="total memory cap (${MEMORY_PER_JOB_GB} GiB/job)"
            fi
        fi

        AVAILABLE_MEM_BYTES=$("$SCRIPT_DIR/pressure_guard.sh" --available-bytes 2>/dev/null || true)
        [[ "$AVAILABLE_MEM_BYTES" =~ ^[0-9]+$ ]] || AVAILABLE_MEM_BYTES=0
        if [[ "$AVAILABLE_MEM_BYTES" -gt 0 ]]; then
            AVAILABLE_MEM_JOBS=$(( AVAILABLE_MEM_BYTES / BYTES_PER_JOB ))
            [[ "$AVAILABLE_MEM_JOBS" -lt 1 ]] && AVAILABLE_MEM_JOBS=1
            if [[ "$JOBS" -gt "$AVAILABLE_MEM_JOBS" ]]; then
                JOBS=$AVAILABLE_MEM_JOBS
                AVAILABLE_MEM_GB=$(( AVAILABLE_MEM_BYTES / 1024 / 1024 / 1024 ))
                JOBS_REASON="available memory cap (${AVAILABLE_MEM_GB} GiB free, ${MEMORY_PER_JOB_GB} GiB/job)"
            fi
        fi
    fi
    JOBS_MAX="${GO2RUST_TEST_JOBS_MAX:-}"
    [[ "$JOBS_MAX" =~ ^[0-9]+$ ]] || JOBS_MAX=0
    if [[ "$JOBS_MAX" -gt 0 ]]; then
        if [[ "$JOBS" -gt "$JOBS_MAX" ]]; then
            JOBS=$JOBS_MAX
            JOBS_REASON="GO2RUST_TEST_JOBS_MAX=$JOBS_MAX"
        fi
    fi
fi

if [[ "$JOBS" -gt 1 ]] && ! command -v parallel >/dev/null 2>&1; then
    echo "GNU parallel is not installed; running tests sequentially."
    JOBS=1
    JOBS_REASON="GNU parallel is not installed"
fi

create_bats_shards() {
    local shard_dir="$1"
    local jobs="$2"
    local preamble_file="$shard_dir/preamble.bats"

    awk '/^# BEGIN GENERATED TESTS/ { exit } { print }' tests.bats > "$preamble_file"
    cp "$preamble_file" "$shard_dir/alone.bats" || return 1

    for ((shard = 1; shard <= jobs; shard++)); do
        local shard_file
        shard_file=$(printf "%s/tests-shard-%02d.bats" "$shard_dir" "$shard")
        cp "$preamble_file" "$shard_file"
        echo "# BEGIN GENERATED TESTS - SHARD $shard/$jobs" >> "$shard_file"
    done

    awk -v shard_dir="$shard_dir" -v jobs="$jobs" -v filter="$FILTER_PATTERN" '
        function runs_alone(dir, config, line) {
            config = dir "/.go2rust.toml"
            while ((getline line < config) > 0) {
                if (line ~ /^[[:space:]]*test_alone[[:space:]]*=[[:space:]]*true[[:space:]]*(#.*)?$/) {
                    close(config)
                    return 1
                }
            }
            close(config)
            return 0
        }
        function emit_block() {
            if (block == "") {
                return
            }
            if (runs_alone(dir)) {
                file = shard_dir "/alone.bats"
            } else {
                shard = (test_index % jobs) + 1
                file = sprintf("%s/tests-shard-%02d.bats", shard_dir, shard)
                test_index++
            }
            printf "%s", block >> file
            close(file)
            block = ""
        }
        /^# BEGIN GENERATED TESTS/ {
            in_tests = 1
            next
        }
        /^# END GENERATED TESTS/ {
            emit_block()
            in_tests = 0
            next
        }
        in_tests && /^@test / {
            emit_block()
            split($0, quoted, "\"")
            if (filter != "" && quoted[2] !~ filter) {
                next
            }
            block = $0 ORS
            next
        }
        in_tests {
            if (block != "") {
                if ($1 == "run_test" || $1 == "run_xfail_test") {
                    split($0, quoted, "\"")
                    dir = quoted[2]
                }
                block = block $0 ORS
            }
            next
        }
    ' tests.bats || return 1

    for ((shard = 1; shard <= jobs; shard++)); do
        local shard_file
        shard_file=$(printf "%s/tests-shard-%02d.bats" "$shard_dir" "$shard")
        echo "# END GENERATED TESTS" >> "$shard_file"
    done
}

tap_test_name() {
    local line="$1"
    if [[ "$line" =~ ^(not )?ok\ [0-9]*\ (.*)$ ]]; then
        echo "${BASH_REMATCH[2]}"
    else
        echo "$line"
    fi
}

# Function to colorize test output
colorize_output() {
    local in_failure=false
    while IFS= read -r line; do
        if [[ "$line" =~ ^"not ok " ]]; then
            # Start of failing test - red X
            local test_name
            test_name=$(tap_test_name "$line")
            # Extract timing if present
            if [[ "$test_name" =~ (.+)" in "([0-9]+ms) ]]; then
                test_name="${BASH_REMATCH[1]}"
                timing_ms="${BASH_REMATCH[2]%ms}"
                timing_s=$(awk "BEGIN {printf \"%.1f\", $timing_ms/1000}")
                if [[ "$VERBOSE" = true ]]; then
                    echo -e "\033[31m✗ $test_name\033[0m \033[90m(${timing_s}s)\033[0m"
                else
                    echo -e "\033[31m✗ $test_name\033[0m"
                fi
            else
                echo -e "\033[31m✗ $test_name\033[0m"
            fi
            in_failure=true
        elif [[ "$line" =~ ^"ok ".*" # skip" ]]; then
            # Skipped test - always shown, with the reason it cannot run here
            local test_name
            test_name=$(tap_test_name "$line")
            local skip_reason="${test_name#* # skip }"
            test_name="${test_name%% # skip*}"
            if [[ "$test_name" =~ (.+)" in "[0-9]+ms$ ]]; then
                test_name="${BASH_REMATCH[1]}"
            fi
            echo -e "\033[36m⊘ $test_name\033[0m \033[90m(skipped: $skip_reason)\033[0m"
            in_failure=false
        elif [[ "$line" =~ ^"ok " ]] && [[ "$line" =~ " XFAIL:" ]]; then
            # XFAIL tests - yellow ⚠ (only show if verbose)
            if [[ "$VERBOSE" = true ]]; then
                local test_name
                test_name=$(tap_test_name "$line")
                # Extract timing if present
                if [[ "$test_name" =~ (.+)" in "([0-9]+ms) ]]; then
                    test_name="${BASH_REMATCH[1]}"
                    timing_ms="${BASH_REMATCH[2]%ms}"
                    timing_s=$(awk "BEGIN {printf \"%.1f\", $timing_ms/1000}")
                    echo -e "\033[33m⚠ $test_name\033[0m \033[90m(${timing_s}s)\033[0m"
                else
                    echo -e "\033[33m⚠ $test_name\033[0m"
                fi
            fi
            in_failure=false
        elif [[ "$line" =~ ^"ok " ]]; then
            # Passing test - green checkmark
            local test_name
            test_name=$(tap_test_name "$line")
            # Extract timing if present
            if [[ "$test_name" =~ (.+)" in "([0-9]+ms) ]]; then
                test_name="${BASH_REMATCH[1]}"
                timing_ms="${BASH_REMATCH[2]%ms}"
                timing_s=$(awk "BEGIN {printf \"%.1f\", $timing_ms/1000}")
                if [[ "$VERBOSE" = true ]]; then
                    echo -e "\033[32m✓\033[0m $test_name \033[90m(${timing_s}s)\033[0m"
                else
                    echo -e "\033[32m✓\033[0m $test_name"
                fi
            else
                echo -e "\033[32m✓\033[0m $test_name"
            fi
            in_failure=false
        elif [[ "$line" =~ ^"#" ]] && [[ "$in_failure" = true ]]; then
            # Error details from failed test - red
            echo -e "\033[31m$line\033[0m"
        elif [[ "$line" =~ ^[0-9]+\.\.[0-9]+ ]]; then
            # Test count header - show it
            echo "$line"
        else
            # Other output - only show if verbose or if it's an error
            if [[ "$VERBOSE" = true ]] || [[ "$in_failure" = true ]]; then
                echo "$line"
            fi
        fi
    done
}

# Export timeout for bats to use
export TEST_TIMEOUT="$TIMEOUT"
export TEST_TIMEOUT_KILL_AFTER="${TEST_TIMEOUT_KILL_AFTER:-5s}"

# Build filter pattern if specific tests requested
FILTER_PATTERN=""
if [[ ${#TEST_NAMES[@]} -gt 0 ]]; then
    # Build a regex pattern that matches any of the test names
    FILTER_PATTERN="("
    for i in "${!TEST_NAMES[@]}"; do
        if [[ "$i" -gt 0 ]]; then
            FILTER_PATTERN+="|"
        fi
        FILTER_PATTERN+="^${TEST_NAMES[$i]}$|^XFAIL: ${TEST_NAMES[$i]}$"
    done
    FILTER_PATTERN+=")"
    echo "Running tests matching: ${TEST_NAMES[*]}"
fi
if [[ -n "$RUN_SHARD" ]]; then
    if [[ ! "$RUN_SHARD" =~ ^([0-9]+)/([1-9][0-9]*)$ ]] || [[ "${BASH_REMATCH[1]}" -ge "${BASH_REMATCH[2]}" ]] || [[ ${#TEST_NAMES[@]} -gt 0 ]]; then
        echo "--shard takes I/N with I below N, and no test names"
        exit 1
    fi
    registered_tests=$(sed -n 's/^@test "\(.*\)" {$/\1/p' tests.bats)
    FILTER_PATTERN=$(awk -v shard="${BASH_REMATCH[1]}" -v shards="${BASH_REMATCH[2]}" '(NR - 1) % shards == shard { names = names (names == "" ? "" : "|") $0 } END { print "^(" names ")$" }' <<< "$registered_tests")
    echo "Running shard $RUN_SHARD of the registered tests"
fi

# Record start time
START_TIME=$(date +%s)

# Build bats command based on mode
BATS_ARGS=(-T --tap)
BATS_TARGETS=(tests.bats)
ALONE=""
SHARD_DIR=""
if [[ "$JOBS" -eq 1 ]]; then
    if [[ -n "$JOBS_REASON" ]]; then
        echo "Running tests sequentially ($JOBS_REASON; default timeout: $TIMEOUT per test)..."
    else
        echo "Running tests sequentially (default timeout: $TIMEOUT per test)..."
    fi
else
    echo "Running tests in parallel with $JOBS jobs (default timeout: $TIMEOUT per test)..."
    SHARD_DIR=$(mktemp -d "${TMPDIR:-/tmp}/go2rust-bats-shards.XXXXXX")
    echo "$$" > "$SHARD_DIR/go2rust-test.pid"
    create_bats_shards "$SHARD_DIR" "$JOBS" || exit 1
    BATS_TARGETS=("$SHARD_DIR"/tests-shard-*.bats)
    if grep -q '^@test ' "${BATS_TARGETS[@]}"; then
        BATS_ARGS+=(-j "$JOBS")
        if grep -q '^@test ' "$SHARD_DIR/alone.bats"; then
            ALONE="$SHARD_DIR/alone.bats"
        fi
    else
        BATS_TARGETS=("$SHARD_DIR/alone.bats")
    fi
fi

if [[ "$TRANSPILE_ONLY" = true ]]; then
    echo "Transpile-only mode: skipping fixture Cargo build/run."
fi

# Add filter if specified
if [[ "$JOBS" -eq 1 && -n "$FILTER_PATTERN" ]]; then
    BATS_ARGS+=(--filter "$FILTER_PATTERN")
fi

# Run tests and capture output
TEST_OUTPUT=$(run_with_pressure_monitor bats "${BATS_ARGS[@]}" "${BATS_TARGETS[@]}" 2>&1)
BATS_STATUS=$?
if [[ -n "$ALONE" ]]; then
    alone_output=$(run_with_pressure_monitor bats -T --tap "$ALONE" 2>&1) || BATS_STATUS=$?
    TEST_OUTPUT+=$'\n'"$alone_output"
fi

remaining_xfails=(tests/XFAIL/*/main.go)
if [[ "${registered_xfails[*]}" != "${remaining_xfails[*]}" ]]; then
    update_generated_tests
fi

# Display the output with colors
echo "$TEST_OUTPUT" | colorize_output

# Display test summary for both modes
echo ""
echo -e "\033[1mTest Summary:\033[0m"
echo "============="

# Calculate and display total time
END_TIME=$(date +%s)
TOTAL_TIME=$((END_TIME - START_TIME))
echo -e "\033[90mTotal time: ${TOTAL_TIME}s\033[0m"

# Count all test types from the captured output
SKIPPED=$(awk '/^ok / && / # skip/ { count++ } END { print count + 0 }' <<< "$TEST_OUTPUT")
PASSING=$(awk '/^ok / && !/XFAIL/ && !/ # skip/ { count++ } END { print count + 0 }' <<< "$TEST_OUTPUT")
FAILING=$(awk '/^not ok / && !/XFAIL/ { count++ } END { print count + 0 }' <<< "$TEST_OUTPUT")
# Only count XFAIL tests from actual test result lines (ok or not ok), not error messages
XFAIL_TOTAL=$(awk '/^(ok |not ok )/ && /XFAIL/ && !/ # skip/ { count++ } END { print count + 0 }' <<< "$TEST_OUTPUT")
TOTAL=$((PASSING + FAILING + XFAIL_TOTAL + SKIPPED))

if [[ "$TOTAL" -eq 0 ]]; then
    echo -e "\033[31m✗ No test results were reported.\033[0m"
    if [[ -n "$TEST_OUTPUT" ]]; then
        echo "$TEST_OUTPUT"
    fi
    exit 1
fi

# Display with colors and symbols
echo -e "\033[32m✓ Passing: $PASSING/$TOTAL\033[0m"
if [[ "$FAILING" -gt 0 ]]; then
    echo -e "\033[31m✗ Failing: $FAILING/$TOTAL\033[0m"
fi
echo -e "\033[33m⚠ XFAIL: $XFAIL_TOTAL/$TOTAL\033[0m"
if [[ "$SKIPPED" -gt 0 ]]; then
    echo -e "\033[36m⊘ Skipped: $SKIPPED/$TOTAL\033[0m"
fi

if [[ "$FAILING" -gt 0 ]]; then
    echo ""
    echo -e "\033[31mFailed tests:\033[0m"
    while IFS= read -r line; do
        if [[ "$line" =~ ^"not ok " ]] && [[ "$line" != *XFAIL* ]]; then
            failed_test_name=$(tap_test_name "$line")
            echo -e "\033[31m  - $failed_test_name\033[0m"
        fi
    done <<< "$TEST_OUTPUT"
fi

exit "$BATS_STATUS"
