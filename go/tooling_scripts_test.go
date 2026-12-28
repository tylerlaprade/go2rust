package main

import (
	"os"
	"os/exec"
	"path/filepath"
	"slices"
	"strings"
	"testing"
)

func TestCleanupScriptSweepsAllGeneratedTempRoots(t *testing.T) {
	data, err := os.ReadFile("../cleanup.sh")
	if err != nil {
		t.Fatalf("ReadFile(cleanup.sh) error = %v", err)
	}
	script := string(data)
	for _, want := range []string{
		"go2rust-test.*",
		"go2rust-bats-shards.*",
		"go2rust-cargo-target.*",
		"go2rust-rust-work.*",
		"go2rust-tests-list.*",
		"go2rust-test-phase.*",
		"go2rust-cargo-output.*",
		"go2rust-rust-diff.*",
		"go2rust-stdout.*",
		"go2rust-stderr.*",
		"go2rust-test-binary.*",
		"go2rust-bats-gocache",
		"go2rust-go-cache",
		"go2rust-go-cache.*",
		"go2rust-go-vet-cache.*",
	} {
		if !strings.Contains(script, want) {
			t.Fatalf("cleanup.sh stale-temp sweep should include %q", want)
		}
	}
}

func TestTestScriptDelegatesStaleSweepToCleanupScript(t *testing.T) {
	data, err := os.ReadFile("../test.sh")
	if err != nil {
		t.Fatalf("ReadFile(test.sh) error = %v", err)
	}
	script := string(data)
	for _, want := range []string{
		`SCRIPT_DIR=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)`,
		`GO2RUST_TEST_CLEAN_STALE`,
		`GO2RUST_TEST_CLEAN_AGE_MINUTES`,
		`cleanup_stale_test_artifacts()`,
		`"$SCRIPT_DIR/cleanup.sh" --age-minutes "${GO2RUST_TEST_CLEAN_AGE_MINUTES:-60}" --keep-repo-artifacts`,
		`echo "$$" > "$TEST_GOCACHE_DIR/go2rust-test.pid"`,
		`echo "$$" > "$BUILT_TEST_BINARY_DIR/go2rust-test.pid"`,
		`echo "$$" > "$SHARD_DIR/go2rust-test.pid"`,
	} {
		if !strings.Contains(script, want) {
			t.Fatalf("test.sh should delegate stale-temp sweep through cleanup.sh; missing %q", want)
		}
	}
	if strings.Contains(script, `-exec rm -rf {} +`) {
		t.Fatalf("test.sh should not delete temp directories without checking owner pid markers")
	}
}

func TestCleanupScriptStaleSweepRespectsOwnerPidMarkers(t *testing.T) {
	data, err := os.ReadFile("../cleanup.sh")
	if err != nil {
		t.Fatalf("ReadFile(cleanup.sh) error = %v", err)
	}
	script := string(data)
	for _, want := range []string{
		`pid_is_active()`,
		`active_pid_from_file()`,
		`maybe_remove_temp_dir()`,
		`active_pid=$(set -e; active_pid_from_file "$dir/$pid_name")`,
		`if [[ -n "$active_pid" ]]; then`,
		`while IFS= read -r dir; do`,
		`maybe_remove_temp_dir "$dir"`,
		`self_transpile_check.pid`,
		`go2rust-test.pid`,
		`go2rust-vet.pid`,
	} {
		if !strings.Contains(script, want) {
			t.Fatalf("cleanup.sh stale-temp sweep should respect owner pid markers; missing %q", want)
		}
	}
	if strings.Contains(script, `-exec rm -rf {} +`) {
		t.Fatalf("cleanup.sh should not delete temp directories without checking owner pid markers")
	}
}

func TestCleanupScriptStaleSweepScansCanonicalTempRoots(t *testing.T) {
	data, err := os.ReadFile("../cleanup.sh")
	if err != nil {
		t.Fatalf("ReadFile(cleanup.sh) error = %v", err)
	}
	script := string(data)
	for _, want := range []string{
		`add_tmp_root "${TMPDIR:-}"`,
		`add_tmp_root "/tmp"`,
		`add_tmp_root "/private/tmp"`,
		`local root="${1%/}"`,
		`[[ "$tmp_root_list" != *":$root:"* ]] || return 0`,
	} {
		if !strings.Contains(script, want) {
			t.Fatalf("cleanup.sh stale-temp sweep should scan canonical temp roots; missing %q", want)
		}
	}
}

func TestScriptsUseNamedGo2RustTempPaths(t *testing.T) {
	testSh, err := os.ReadFile("../test.sh")
	if err != nil {
		t.Fatalf("ReadFile(test.sh) error = %v", err)
	}
	bats, err := os.ReadFile("../tests.bats")
	if err != nil {
		t.Fatalf("ReadFile(tests.bats) error = %v", err)
	}
	combined := string(testSh) + "\n" + string(bats)
	for _, want := range []string{
		`mktemp "${TMPDIR:-/tmp}/go2rust-tests-list.XXXXXX"`,
		`mktemp -d "${TMPDIR:-/tmp}/go2rust-test-binary.XXXXXX"`,
		`mktemp -d "${TMPDIR:-/tmp}/go2rust-go-cache.XXXXXX"`,
		`mktemp -d "$tmp_root/go2rust-rust-work.XXXXXX"`,
		`mktemp "$diff_root/go2rust-rust-diff.XXXXXX"`,
		`mktemp "${TMPDIR:-/tmp}/go2rust-test-phase.XXXXXX"`,
		`mktemp "${TMPDIR:-/tmp}/go2rust-cargo-output.XXXXXX"`,
	} {
		if !strings.Contains(combined, want) {
			t.Fatalf("scripts should use named go2rust temp path %q", want)
		}
	}
	for _, forbidden := range []string{
		"temp_file=$(mktemp)",
		"temp_dir=$(mktemp -d)",
		"/tmp/go2rust-rust-diff.$$",
	} {
		if strings.Contains(combined, forbidden) {
			t.Fatalf("scripts should not use anonymous temp path %q", forbidden)
		}
	}
}

func TestTestScriptDefaultsGoCacheToTemp(t *testing.T) {
	data, err := os.ReadFile("../test.sh")
	if err != nil {
		t.Fatalf("ReadFile(test.sh) error = %v", err)
	}
	script := string(data)
	for _, want := range []string{
		`TEST_GOCACHE_DIR=""`,
		`[[ -n "$TEST_GOCACHE_DIR" ]] && rm -rf "$TEST_GOCACHE_DIR"`,
		`if [[ -z "${GOCACHE:-}" ]]; then`,
		`TEST_GOCACHE_DIR=$(mktemp -d "${TMPDIR:-/tmp}/go2rust-go-cache.XXXXXX")`,
		`export GOCACHE="$TEST_GOCACHE_DIR"`,
	} {
		if !strings.Contains(script, want) {
			t.Fatalf("test.sh should use a temporary GOCACHE by default; missing %q", want)
		}
	}
}

func TestTestScriptHelpExitsBeforeGeneratedFiles(t *testing.T) {
	data, err := os.ReadFile("../test.sh")
	if err != nil {
		t.Fatalf("ReadFile(test.sh) error = %v", err)
	}
	script := string(data)
	parseIndex := strings.Index(script, "# Parse command line arguments before acquiring the test lock")
	helpExitIndex := strings.Index(script, `if [[ "$HELP" = true ]]; then`)
	lockIndex := strings.Index(script, "# Single-instance lock")
	generateIndex := strings.Index(script, "# Generate test cases and update the GENERATED TESTS section in tests.bats")
	if parseIndex < 0 || helpExitIndex < 0 || lockIndex < 0 || generateIndex < 0 {
		t.Fatalf("test.sh should parse help before lock/generation; parse=%d help=%d lock=%d generate=%d", parseIndex, helpExitIndex, lockIndex, generateIndex)
	}
	if parseIndex > lockIndex || helpExitIndex > lockIndex || helpExitIndex > generateIndex {
		t.Fatalf("test.sh --help should exit before acquiring the test lock or rewriting tests.bats")
	}
}

func TestGoVetScriptUsesGuardedTempGoCache(t *testing.T) {
	data, err := os.ReadFile("../go_vet.sh")
	if err != nil {
		t.Fatalf("ReadFile(go_vet.sh) error = %v", err)
	}
	script := string(data)
	for _, want := range []string{
		`GO_VET_GOCACHE_DIR=""`,
		`"$repo_root/cleanup.sh" --age-minutes "${GO2RUST_GO_VET_CLEAN_AGE_MINUTES:-60}" --keep-repo-artifacts`,
		`GO2RUST_GO_VET_MIN_AVAILABLE_MEM_MB Minimum available memory before go vet (default: 512; 0 disables).`,
		`GO2RUST_GO_VET_SKIP_PRESSURE_GUARD=1`,
		`enforce_available_memory_floor()`,
		`"$repo_root/pressure_guard.sh"`,
		`--min-env GO2RUST_GO_VET_MIN_AVAILABLE_MEM_MB`,
		`--default-min-mb 512`,
		`--skip-env GO2RUST_GO_VET_SKIP_PRESSURE_GUARD`,
		`--label "go vet"`,
		`./cleanup.sh --pressure --quick`,
		`GO_VET_GOCACHE_DIR=$(mktemp -d "${TMPDIR:-/tmp}/go2rust-go-vet-cache.XXXXXX")`,
		`echo "$$" > "$GO_VET_GOCACHE_DIR/go2rust-vet.pid"`,
		`export GOCACHE="$GO_VET_GOCACHE_DIR"`,
		`go vet ./go "$@"`,
	} {
		if !strings.Contains(script, want) {
			t.Fatalf("go_vet.sh should run guarded vet with an owned temp GOCACHE; missing %q", want)
		}
	}

	guardIndex := strings.LastIndex(script, "\nenforce_available_memory_floor\n")
	goVetIndex := strings.Index(script, `go vet ./go "$@"`)
	if guardIndex < 0 || goVetIndex < 0 {
		t.Fatalf("go_vet.sh should call the memory guard before the go vet invocation")
	}
	if guardIndex > goVetIndex {
		t.Fatalf("go_vet.sh should run the memory-pressure guard before go vet")
	}
}

func TestHkGoVetUsesGuardedWrapper(t *testing.T) {
	data, err := os.ReadFile("../hk.pkl")
	if err != nil {
		t.Fatalf("ReadFile(hk.pkl) error = %v", err)
	}
	script := string(data)
	if !strings.Contains(script, `check = "./go_vet.sh"`) {
		t.Fatalf("hk go-vet step should use the guarded go_vet.sh wrapper")
	}
	if strings.Contains(script, `check = "go vet ./go"`) {
		t.Fatalf("hk go-vet step should not bypass the memory guard")
	}
}

func TestGoTestScriptUsesOwnedTempGoCache(t *testing.T) {
	data, err := os.ReadFile("../go_test.sh")
	if err != nil {
		t.Fatalf("ReadFile(go_test.sh) error = %v", err)
	}
	script := string(data)
	for _, want := range []string{
		`GO_TEST_GOCACHE_DIR=""`,
		`"$repo_root/cleanup.sh" --age-minutes "${GO2RUST_GO_TEST_CLEAN_AGE_MINUTES:-60}" --keep-repo-artifacts`,
		`GO_TEST_GOCACHE_DIR=$(mktemp -d "${TMPDIR:-/tmp}/go2rust-go-cache.XXXXXX")`,
		`echo "$$" > "$GO_TEST_GOCACHE_DIR/go2rust-test.pid"`,
		`export GOCACHE="$GO_TEST_GOCACHE_DIR"`,
		`[[ -n "$GO_TEST_GOCACHE_DIR" ]]`,
		`rm -rf "$GO_TEST_GOCACHE_DIR"`,
		`go test ./go "$@"`,
	} {
		if !strings.Contains(script, want) {
			t.Fatalf("go_test.sh should run focused Go tests with an owned temp GOCACHE; missing %q", want)
		}
	}
}

func TestGoTestScriptRefusesUnderMemoryPressure(t *testing.T) {
	data, err := os.ReadFile("../go_test.sh")
	if err != nil {
		t.Fatalf("ReadFile(go_test.sh) error = %v", err)
	}
	script := string(data)
	for _, want := range []string{
		`GO2RUST_GO_TEST_MIN_AVAILABLE_MEM_MB Minimum available memory before go test (default: 512; 0 disables).`,
		`GO2RUST_GO_TEST_SKIP_PRESSURE_GUARD=1`,
		`enforce_available_memory_floor()`,
		`GO2RUST_GO_TEST_MIN_AVAILABLE_MEM_MB`,
		`"$repo_root/pressure_guard.sh"`,
		`--min-env GO2RUST_GO_TEST_MIN_AVAILABLE_MEM_MB`,
		`--default-min-mb 512`,
		`--skip-env GO2RUST_GO_TEST_SKIP_PRESSURE_GUARD`,
		`--label "go test"`,
		`|| exit $?`,
		`./cleanup.sh --pressure --quick`,
		`enforce_available_memory_floor`,
		`go test ./go "$@"`,
	} {
		if !strings.Contains(script, want) {
			t.Fatalf("go_test.sh should refuse to start under memory pressure; missing %q", want)
		}
	}

	guardIndex := strings.LastIndex(script, "\nenforce_available_memory_floor\n")
	goTestIndex := strings.Index(script, `go test ./go "$@"`)
	if guardIndex < 0 || goTestIndex < 0 {
		t.Fatalf("go_test.sh should call the memory guard before the go test invocation")
	}
	if guardIndex > goTestIndex {
		t.Fatalf("go_test.sh should run the memory-pressure guard before go test")
	}
}

func TestPressureGuardScriptOwnsAvailableMemoryDetection(t *testing.T) {
	data, err := os.ReadFile("../pressure_guard.sh")
	if err != nil {
		t.Fatalf("ReadFile(pressure_guard.sh) error = %v", err)
	}
	script := string(data)
	for _, want := range []string{
		`--available-bytes`,
		`--min-env`,
		`--default-min-mb`,
		`--skip-env`,
		`"${!skip_env:-}" =~ ^(1|true|TRUE|yes|YES)$`,
		`detect_available_memory_bytes()`,
		`/MemAvailable/`,
		`vm_stat`,
		`/Pages inactive:/`,
		`/Pages purgeable:/`,
		`(free_pages + inactive_pages + speculative_pages + purgeable_pages) * page_size`,
		`memory_pressure`,
		`System-wide memory free percentage:`,
		`available memory is ${available_mb} MiB`,
		`Refusing to start $label while the machine is under memory pressure.`,
	} {
		if !strings.Contains(script, want) {
			t.Fatalf("pressure_guard.sh should own memory-pressure detection; missing %q", want)
		}
	}
	vmStatIndex := strings.Index(script, `if command -v vm_stat`)
	memoryPressureIndex := strings.Index(script, `if command -v memory_pressure`)
	if vmStatIndex < 0 || memoryPressureIndex < 0 || vmStatIndex > memoryPressureIndex {
		t.Fatalf("pressure_guard.sh should prefer vm_stat over memory_pressure for current macOS pressure")
	}
}

func TestLaneUsesSharedAvailableMemoryDetection(t *testing.T) {
	data, err := os.ReadFile("../lane.sh")
	if err != nil {
		t.Fatalf("ReadFile(lane.sh) error = %v", err)
	}
	script := string(data)
	if !strings.Contains(script, `"$REPO/pressure_guard.sh" --available-bytes`) {
		t.Fatalf("lane.sh should get available memory from pressure_guard.sh")
	}
	if strings.Contains(script, `vm_stat`) {
		t.Fatalf("lane.sh should not keep a second macOS available-memory calculation")
	}
}

func TestPressureRunScriptTerminatesWorkWhenMemoryCollapses(t *testing.T) {
	data, err := os.ReadFile("../pressure_run.sh")
	if err != nil {
		t.Fatalf("ReadFile(pressure_run.sh) error = %v", err)
	}
	script := string(data)
	for _, want := range []string{
		`--interval-seconds`,
		`GO2RUST_PRESSURE_RUN_INTERVAL_SECONDS`,
		`"$repo_root/pressure_guard.sh" --available-bytes`,
		`terminate_tree()`,
		`kill_tree()`,
		`ps -o pid= -P "$pid"`,
		`Terminating $label to prevent deeper memory pressure.`,
		`Run ./cleanup.sh --pressure --quick to inspect current pressure.`,
		`exit 137`,
	} {
		if !strings.Contains(script, want) {
			t.Fatalf("pressure_run.sh should monitor and terminate child work under memory pressure; missing %q", want)
		}
	}
}

func TestValidationScriptsUsePressureRunForLongCommands(t *testing.T) {
	testScript, err := os.ReadFile("../test.sh")
	if err != nil {
		t.Fatalf("ReadFile(test.sh) error = %v", err)
	}
	goTestScript, err := os.ReadFile("../go_test.sh")
	if err != nil {
		t.Fatalf("ReadFile(go_test.sh) error = %v", err)
	}
	goVetScript, err := os.ReadFile("../go_vet.sh")
	if err != nil {
		t.Fatalf("ReadFile(go_vet.sh) error = %v", err)
	}
	selfScript, err := os.ReadFile("../self_transpile_check.sh")
	if err != nil {
		t.Fatalf("ReadFile(self_transpile_check.sh) error = %v", err)
	}
	for _, want := range []string{
		`run_with_pressure_monitor()`,
		`"$SCRIPT_DIR/pressure_run.sh"`,
		`run_with_pressure_monitor go build -o "$BUILT_TEST_BINARY" ./go`,
		`TEST_OUTPUT=$(run_with_pressure_monitor bats "${BATS_ARGS[@]}" "${BATS_TARGETS[@]}" 2>&1)`,
	} {
		if !strings.Contains(string(testScript), want) {
			t.Fatalf("test.sh should run long fixture commands through pressure_run.sh; missing %q", want)
		}
	}
	for _, want := range []string{
		`"$repo_root/pressure_run.sh"`,
		`-- go test ./go "$@"`,
	} {
		if !strings.Contains(string(goTestScript), want) {
			t.Fatalf("go_test.sh should run go test through pressure_run.sh; missing %q", want)
		}
	}
	for _, want := range []string{
		`"$repo_root/pressure_run.sh"`,
		`-- go vet ./go "$@"`,
	} {
		if !strings.Contains(string(goVetScript), want) {
			t.Fatalf("go_vet.sh should run go vet through pressure_run.sh; missing %q", want)
		}
	}
	for _, want := range []string{
		`run_self_with_pressure_monitor()`,
		`"$repo_root/pressure_run.sh"`,
		`run_self_with_pressure_monitor go build -o "$work/go2rust" "$repo_root/go"`,
		`run_self_with_pressure_monitor cargo "${cargo_offline_args[@]}" check`,
		`run_self_with_pressure_monitor cargo "${cargo_offline_args[@]}" build`,
		`run_self_with_pressure_monitor ./test.sh "${behavior_args[@]}" "${behavior_tests[@]}"`,
		`cp "$repo_root/pressure_run.sh" "$suite/pressure_run.sh"`,
	} {
		if !strings.Contains(string(selfScript), want) {
			t.Fatalf("self_transpile_check.sh should run long commands through pressure_run.sh; missing %q", want)
		}
	}
}

func TestTestScriptDefaultJobsRespectMemoryHeadroom(t *testing.T) {
	data, err := os.ReadFile("../test.sh")
	if err != nil {
		t.Fatalf("ReadFile(test.sh) error = %v", err)
	}
	script := string(data)
	for _, want := range []string{
		`MEM_BYTES=$(sysctl -n hw.memsize`,
		`GO2RUST_TEST_MEMORY_PER_JOB_GB`,
		`MEM_JOBS=$(( MEM_BYTES / BYTES_PER_JOB ))`,
		`JOBS_REASON="total memory cap (${MEMORY_PER_JOB_GB} GiB/job)"`,
		`GO2RUST_TEST_JOBS_MAX`,
		`JOBS_REASON="GO2RUST_TEST_JOBS_MAX=$JOBS_MAX"`,
	} {
		if !strings.Contains(script, want) {
			t.Fatalf("test.sh should bound default jobs by memory headroom; missing %q", want)
		}
	}
}

func TestTestScriptDefaultJobsRespectCurrentMemoryPressure(t *testing.T) {
	data, err := os.ReadFile("../test.sh")
	if err != nil {
		t.Fatalf("ReadFile(test.sh) error = %v", err)
	}
	script := string(data)
	for _, want := range []string{
		`"$SCRIPT_DIR/pressure_guard.sh" --available-bytes`,
		`AVAILABLE_MEM_JOBS=$(( AVAILABLE_MEM_BYTES / BYTES_PER_JOB ))`,
		`AVAILABLE_MEM_GB=$(( AVAILABLE_MEM_BYTES / 1024 / 1024 / 1024 ))`,
		`JOBS_REASON="available memory cap (${AVAILABLE_MEM_GB} GiB free, ${MEMORY_PER_JOB_GB} GiB/job)"`,
	} {
		if !strings.Contains(script, want) {
			t.Fatalf("test.sh should cap default jobs by current memory pressure; missing %q", want)
		}
	}

}

func TestTestScriptRefusesFixtureCargoUnderSevereMemoryPressure(t *testing.T) {
	data, err := os.ReadFile("../test.sh")
	if err != nil {
		t.Fatalf("ReadFile(test.sh) error = %v", err)
	}
	script := string(data)
	for _, want := range []string{
		`GO2RUST_TEST_MIN_AVAILABLE_MEM_MB`,
		`GO2RUST_TEST_SKIP_PRESSURE_GUARD`,
		`enforce_fixture_memory_floor`,
		`"$SCRIPT_DIR/pressure_guard.sh"`,
		`--min-env "$min_var"`,
		`--default-min-mb "$default_min_mb"`,
		`--skip-env GO2RUST_TEST_SKIP_PRESSURE_GUARD`,
		`--label "$work_label"`,
		`|| exit $?`,
		`./cleanup.sh --pressure --quick`,
		`GO2RUST_TEST_SKIP_PRESSURE_GUARD=1`,
		`enforce_fixture_memory_floor GO2RUST_TEST_MIN_AVAILABLE_MEM_MB 1024 "fixture Cargo work"`,
	} {
		if !strings.Contains(script, want) {
			t.Fatalf("test.sh should refuse fixture Cargo work under severe memory pressure; missing %q", want)
		}
	}

	guardIndex := strings.Index(script, `enforce_fixture_memory_floor GO2RUST_TEST_MIN_AVAILABLE_MEM_MB 1024 "fixture Cargo work"`)
	lockIndex := strings.Index(script, `# Single-instance lock`)
	buildIndex := strings.Index(script, `go build -o "$BUILT_TEST_BINARY" ./go`)
	if guardIndex < 0 || buildIndex < 0 || guardIndex > buildIndex {
		t.Fatalf("test.sh should run the memory-pressure guard before building the fixture transpiler")
	}
	if lockIndex < 0 || guardIndex > lockIndex {
		t.Fatalf("test.sh should run the memory-pressure guard before acquiring the test lock")
	}

	transpileOnlyGuardIndex := strings.Index(script, `enforce_fixture_memory_floor GO2RUST_TEST_TRANSPILE_ONLY_MIN_AVAILABLE_MEM_MB 256 "transpile-only fixture work"`)
	if transpileOnlyGuardIndex < 0 || buildIndex < 0 || transpileOnlyGuardIndex > buildIndex {
		t.Fatalf("test.sh should run the transpile-only memory-pressure guard before building the fixture transpiler")
	}
}

func TestTestScriptTranspileOnlySkipsCargoPressureGuard(t *testing.T) {
	data, err := os.ReadFile("../test.sh")
	if err != nil {
		t.Fatalf("ReadFile(test.sh) error = %v", err)
	}
	script := string(data)
	for _, want := range []string{
		`--transpile-only`,
		`TRANSPILE_ONLY=true`,
		`export GO2RUST_TEST_TRANSPILE_ONLY=1`,
		`Transpile-only mode: skipping fixture Cargo build/run.`,
		`if [[ "$TRANSPILE_ONLY" = true ]]; then`,
		`GO2RUST_TEST_TRANSPILE_ONLY_MIN_AVAILABLE_MEM_MB`,
		`enforce_fixture_memory_floor GO2RUST_TEST_TRANSPILE_ONLY_MIN_AVAILABLE_MEM_MB 256 "transpile-only fixture work"`,
		`enforce_fixture_memory_floor GO2RUST_TEST_MIN_AVAILABLE_MEM_MB 1024 "fixture Cargo work"`,
	} {
		if !strings.Contains(script, want) {
			t.Fatalf("test.sh should expose transpile-only mode with a lighter pressure gate; missing %q", want)
		}
	}
}

func TestTestScriptLowMemoryModeBoundsJobs(t *testing.T) {
	data, err := os.ReadFile("../test.sh")
	if err != nil {
		t.Fatalf("ReadFile(test.sh) error = %v", err)
	}
	script := string(data)
	for _, want := range []string{
		`LOW_MEMORY="${GO2RUST_LOW_MEMORY:-0}"`,
		`--low-memory`,
		`JOBS=1`,
		`JOBS_REASON="low-memory mode"`,
	} {
		if !strings.Contains(script, want) {
			t.Fatalf("test.sh low-memory mode should force sequential fixture execution; missing %q", want)
		}
	}
}

func TestTestScriptReportsWhyFixtureRunIsSequential(t *testing.T) {
	data, err := os.ReadFile("../test.sh")
	if err != nil {
		t.Fatalf("ReadFile(test.sh) error = %v", err)
	}
	script := string(data)
	for _, want := range []string{
		`JOBS_REASON=""`,
		`JOBS_REASON="GNU parallel is not installed"`,
		`Running tests sequentially ($JOBS_REASON; default timeout: $TIMEOUT per test)...`,
		`Running tests sequentially (default timeout: $TIMEOUT per test)...`,
		`Timeout for each run of a test's program (default: 15s)`,
	} {
		if !strings.Contains(script, want) {
			t.Fatalf("test.sh should report why it selected sequential mode; missing %q", want)
		}
	}
}

func TestTestScriptCapsNestedCargoByDefault(t *testing.T) {
	data, err := os.ReadFile("../test.sh")
	if err != nil {
		t.Fatalf("ReadFile(test.sh) error = %v", err)
	}
	script := string(data)
	for _, want := range []string{
		`Fixture-level parallelism controls suite throughput`,
		`export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-1}"`,
		`export CARGO_INCREMENTAL="${CARGO_INCREMENTAL:-0}"`,
		`export CARGO_PROFILE_DEV_DEBUG="${CARGO_PROFILE_DEV_DEBUG:-0}"`,
		`export CARGO_PROFILE_DEV_INCREMENTAL="${CARGO_PROFILE_DEV_INCREMENTAL:-false}"`,
		`export RUSTFLAGS="${RUSTFLAGS:--Awarnings -C debuginfo=0}"`,
	} {
		if !strings.Contains(script, want) {
			t.Fatalf("test.sh should cap nested Cargo memory use by default; missing %q", want)
		}
	}
}

func TestFixtureCargoUsesCachedOfflineMode(t *testing.T) {
	testScript, err := os.ReadFile("../test.sh")
	if err != nil {
		t.Fatalf("ReadFile(test.sh) error = %v", err)
	}
	batsFile, err := os.ReadFile("../tests.bats")
	if err != nil {
		t.Fatalf("ReadFile(tests.bats) error = %v", err)
	}
	for _, want := range []string{
		`GO2RUST_CARGO_OFFLINE_ARGS=""`,
		`case "${GO2RUST_CARGO_OFFLINE:-auto}" in`,
		`compgen -G "$cargo_home/registry/index/*"`,
		`GO2RUST_CARGO_OFFLINE_ARGS="--offline"`,
	} {
		if !strings.Contains(string(testScript), want) {
			t.Fatalf("test.sh should expose cached Cargo offline mode; missing %q", want)
		}
	}
	for _, want := range []string{
		`cargo_run_quiet()`,
		`read -r -a cargo_offline_args <<< "${GO2RUST_CARGO_OFFLINE_ARGS:-}"`,
		`run_with_prefix cargo "${cargo_offline_args[@]}" run --quiet`,
		`cargo "${cargo_offline_args[@]}" run --quiet`,
	} {
		if !strings.Contains(string(batsFile), want) {
			t.Fatalf("tests.bats should pass cached Cargo offline args to fixture runs; missing %q", want)
		}
	}
}

func TestTestScriptBuildsDefaultBinaryInTemp(t *testing.T) {
	data, err := os.ReadFile("../test.sh")
	if err != nil {
		t.Fatalf("ReadFile(test.sh) error = %v", err)
	}
	script := string(data)
	for _, want := range []string{
		`BUILT_TEST_BINARY_DIR=$(mktemp -d "${TMPDIR:-/tmp}/go2rust-test-binary.XXXXXX")`,
		`BUILT_TEST_BINARY="$BUILT_TEST_BINARY_DIR/go2rust"`,
		`go build -o "$BUILT_TEST_BINARY" ./go`,
		`chmod +x "$BUILT_TEST_BINARY"`,
		`GO2RUST_TEST_BINARY="$BUILT_TEST_BINARY"`,
	} {
		if !strings.Contains(script, want) {
			t.Fatalf("test.sh should build the default transpiler binary in temp storage; missing %q", want)
		}
	}
	if strings.Contains(script, "go build -o go2rust ./go") {
		t.Fatalf("test.sh should not leave the default transpiler binary in the repo root")
	}
	buildIndex := strings.Index(script, `BUILT_TEST_BINARY_DIR=$(mktemp -d "${TMPDIR:-/tmp}/go2rust-test-binary.XXXXXX")`)
	if buildIndex < 0 {
		t.Fatalf("test.sh should create the current temp binary in a named temp directory")
	}
	sweepIndex := strings.LastIndex(script[:buildIndex], `cleanup_stale_test_artifacts`)
	if sweepIndex < 0 {
		t.Fatalf("test.sh should invoke stale temp cleanup before creating the current temp binary")
	}
}

func TestBatsMarksPerTestTempRootOwner(t *testing.T) {
	script := readBatsWithFixtureRunners(t)
	for _, want := range []string{
		`test_tmp_root=$(mktemp -d "${tmp_parent%/}/go2rust-test.XXXXXX")`,
		`echo "$$" > "$test_tmp_root/go2rust-test.pid"`,
		`echo "$$" > "$cargo_target_dir/go2rust-test.pid"`,
	} {
		if !strings.Contains(script, want) {
			t.Fatalf("tests.bats should mark per-test temp roots with their owner pid; missing %q", want)
		}
	}
}

func TestBatsRetriesCargoBuildOnlineWhenOfflineCacheLacksCrates(t *testing.T) {
	script := readBatsWithFixtureRunners(t)
	for _, want := range []string{
		`if [[ "$cargo_build_exit_code" -ne 0 && ${#cargo_offline_args[@]} -gt 0 ]] && grep -q -- "--offline" "$cargo_output_file"; then`,
		`cargo_offline_args=()`,
	} {
		if !strings.Contains(script, want) {
			t.Fatalf("tests.bats should rebuild without --offline when Cargo blames offline mode; missing %q", want)
		}
	}
}

func TestBatsTranspileOnlySkipsCargoWithoutXfailPromotion(t *testing.T) {
	data, err := os.ReadFile("../tests.bats")
	if err != nil {
		t.Fatalf("ReadFile(tests.bats) error = %v", err)
	}
	script := string(data)
	for _, want := range []string{
		`if [[ "${GO2RUST_TEST_TRANSPILE_ONLY:-0}" = "1" ]]; then`,
		`return 0`,
		`note_fixture_phase "cargo build"`,
		`Promoting XFAIL test`,
	} {
		if !strings.Contains(script, want) {
			t.Fatalf("tests.bats should support transpile-only fixture runs; missing %q", want)
		}
	}

	transpileOnlyIndex := strings.Index(script, `if [[ "${GO2RUST_TEST_TRANSPILE_ONLY:-0}" = "1" ]]; then`)
	cargoBuildIndex := strings.Index(script, `note_fixture_phase "cargo build"`)
	if transpileOnlyIndex < 0 || cargoBuildIndex < 0 || transpileOnlyIndex > cargoBuildIndex {
		t.Fatalf("tests.bats should return from run_transpile_and_compare before Cargo in transpile-only mode")
	}

	promotionIndex := strings.Index(script, `Promoting XFAIL test`)
	if promotionIndex < 0 {
		t.Fatalf("tests.bats should still contain the normal XFAIL promotion path")
	}
	xfailGuardIndex := strings.LastIndex(script[:promotionIndex], `if [[ "${GO2RUST_TEST_TRANSPILE_ONLY:-0}" = "1" ]]; then`)
	if xfailGuardIndex < 0 {
		t.Fatalf("tests.bats should guard XFAIL promotion in transpile-only mode")
	}
}

func TestCleanupScriptRemovesKnownGo2RustArtifacts(t *testing.T) {
	data, err := os.ReadFile("../cleanup.sh")
	if err != nil {
		t.Fatalf("ReadFile(cleanup.sh) error = %v", err)
	}
	script := string(data)
	for _, want := range []string{
		`go2rust-self.*`,
		`go2rust-test.*`,
		`go2rust-bats-shards.*`,
		`go2rust-cargo-home`,
		`go2rust-cargo-home.*`,
		`go2rust-cargo-source-*`,
		`go2rust-cargo-target.*`,
		`go2rust-self-cargo-home`,
		`go2rust-self-cargo-home.*`,
		`go2rust-test-binary.*`,
		`go2rust-bats-gocache`,
		`go2rust-go-cache`,
		`go2rust-go-cache.*`,
		`go2rust-rust-work.*`,
		`go2rust-tests-list.*`,
		`go2rust-debug-*.log`,
		`go2rust-sample-*`,
		`go2rust-rust-diff.*`,
		`go2rust-stdout.*`,
		`go2rust-stderr.*`,
		`go2rust-*`,
		`self_transpile_check.pid`,
		`go2rust-test.pid`,
		`if [[ "$age_minutes" -gt 0 ]]; then`,
		`age_args=(-mmin +"$age_minutes")`,
		`"$repo_root/go2rust" "$repo_root/transpiler" "$repo_root/test" "$repo_root/go/go" "$repo_root/target"`,
		`cleanup_ignored_test_locks()`,
		`find "$tests_root" -type f -name Cargo.lock -print`,
		`git -C "$repo_root" check-ignore -q -- "$rel"`,
	} {
		if !strings.Contains(script, want) {
			t.Fatalf("cleanup.sh should cover go2rust temp/build artifact %q", want)
		}
	}
}

func TestCleanupSummaryCanReportActiveTempRoots(t *testing.T) {
	data, err := os.ReadFile("../cleanup.sh")
	if err != nil {
		t.Fatalf("ReadFile(cleanup.sh) error = %v", err)
	}
	script := string(data)
	for _, want := range []string{
		`--show-active`,
		`show_active=false`,
		`show_active=true`,
		`active_pid_from_file()`,
		`report_active_path()`,
		`pid_command()`,
		`active: $path$size (pid $pid via $pid_name`,
		`echo "Active skipped: $active_size across $active_count path(s)"`,
	} {
		if !strings.Contains(script, want) {
			t.Fatalf("cleanup.sh should report active marked temp roots; missing %q", want)
		}
	}
}

func TestCleanupScriptScansCanonicalTempRoots(t *testing.T) {
	data, err := os.ReadFile("../cleanup.sh")
	if err != nil {
		t.Fatalf("ReadFile(cleanup.sh) error = %v", err)
	}
	script := string(data)
	for _, want := range []string{
		`add_tmp_root "${TMPDIR:-}"`,
		`add_tmp_root "/tmp"`,
		`add_tmp_root "/private/tmp"`,
		`local root="${1%/}"`,
	} {
		if !strings.Contains(script, want) {
			t.Fatalf("cleanup.sh should scan canonical temp roots; missing %q", want)
		}
	}
}

func TestCleanupScriptCanReportArtifactSizes(t *testing.T) {
	data, err := os.ReadFile("../cleanup.sh")
	if err != nil {
		t.Fatalf("ReadFile(cleanup.sh) error = %v", err)
	}
	script := string(data)
	for _, want := range []string{
		`--sizes`,
		`show_sizes=false`,
		`path_size_kib()`,
		`du -sk "$1"`,
		`would remove: $path$size`,
		`removing: $path$size`,
	} {
		if !strings.Contains(script, want) {
			t.Fatalf("cleanup.sh should support size-aware cleanup output; missing %q", want)
		}
	}
}

func TestCleanupScriptCanSummarizeReclaimableSpace(t *testing.T) {
	data, err := os.ReadFile("../cleanup.sh")
	if err != nil {
		t.Fatalf("ReadFile(cleanup.sh) error = %v", err)
	}
	script := string(data)
	for _, want := range []string{
		`--summary`,
		`summary=false`,
		`dry_run=true`,
		`show_sizes=true`,
		`total_kib=$((total_kib + size_kib))`,
		`echo "Total reclaimable: $total_size across $candidate_count path(s)"`,
	} {
		if !strings.Contains(script, want) {
			t.Fatalf("cleanup.sh should summarize reclaimable artifact space; missing %q", want)
		}
	}
}

func TestCleanupScriptReportsPlainNoOp(t *testing.T) {
	data, err := os.ReadFile("../cleanup.sh")
	if err != nil {
		t.Fatalf("ReadFile(cleanup.sh) error = %v", err)
	}
	script := string(data)
	for _, want := range []string{
		`elif [[ "$candidate_count" -eq 0 ]]; then`,
		`echo "No cleanup candidates found."`,
	} {
		if !strings.Contains(script, want) {
			t.Fatalf("cleanup.sh should report a plain no-op run; missing %q", want)
		}
	}
}

func TestCleanupScriptDefaultsToPressureSummary(t *testing.T) {
	data, err := os.ReadFile("../cleanup.sh")
	if err != nil {
		t.Fatalf("ReadFile(cleanup.sh) error = %v", err)
	}
	script := string(data)
	for _, want := range []string{
		`With no arguments, print quick pressure diagnostics and cleanup candidates`,
		`if [[ "$invoked_without_args" = true ]]; then`,
		`pressure=true`,
		`quick=true`,
		`dry_run=true`,
		`age_minutes=0`,
		`top_temp_count=0`,
		`top_code_count=0`,
	} {
		if !strings.Contains(script, want) {
			t.Fatalf("cleanup.sh should make no-arg runs diagnostic-only; missing %q", want)
		}
	}
}

func TestCleanupScriptNoArgsPrintsDiagnosticReport(t *testing.T) {
	cmd := exec.Command("../cleanup.sh")
	cmd.Env = []string{
		"GO2RUST_CLEANUP_TOP_TEMP_COUNT=0",
		"GO2RUST_CLEANUP_TOP_CODE_COUNT=0",
	}
	for _, entry := range os.Environ() {
		if strings.HasPrefix(entry, "TMPDIR=") ||
			strings.HasPrefix(entry, "GO2RUST_CLEANUP_TOP_TEMP_COUNT=") ||
			strings.HasPrefix(entry, "GO2RUST_CLEANUP_TOP_CODE_COUNT=") {
			continue
		}
		cmd.Env = append(cmd.Env, entry)
	}
	output, err := cmd.CombinedOutput()
	if err != nil {
		t.Fatalf("cleanup.sh failed: %v\n%s", err, output)
	}
	report := string(output)
	for _, want := range []string{
		"Cleanup script:",
		"Mode: quick pressure summary; no files will be removed.",
		"Filesystem:",
		"Memory:",
		"Cleanup candidates:",
		"Total reclaimable:",
	} {
		if !strings.Contains(report, want) {
			t.Fatalf("cleanup.sh no-arg report should contain %q; got:\n%s", want, report)
		}
	}
}

func TestCleanupPressureReportShowsProcessAndDiskPressure(t *testing.T) {
	data, err := os.ReadFile("../cleanup.sh")
	if err != nil {
		t.Fatalf("ReadFile(cleanup.sh) error = %v", err)
	}
	script := string(data)
	for _, want := range []string{
		`--pressure`,
		`--quick`,
		`--top-temp`,
		`--top-code`,
		`GO2RUST_CLEANUP_TOP_TEMP_COUNT`,
		`GO2RUST_CLEANUP_TOP_CODE_COUNT`,
		`quick=false`,
		`print_pressure_report()`,
		`print_disk_hotspots()`,
		`print_top_code_paths()`,
		`print_top_temp_paths()`,
		`print_size_rows_from_paths()`,
		`process_listing_error_suffix()`,
		`echo "Cleanup script: $repo_root/cleanup.sh"`,
		`echo "Filesystem:"`,
		`echo "Mode: quick pressure summary; no files will be removed."`,
		`echo "Skipped wider home and Code scans in quick mode."`,
		`echo "Memory:"`,
		`vm_stat`,
		`vm_stat_pages_for_label()`,
		`echo "Compressed: $compressed_size stored / $compressor_size occupied"`,
		`ps -axo pid,ppid,%cpu,%mem,rss,comm -r`,
		`ps -axo pid,ppid,%mem,%cpu,rss,comm -m`,
		`rust_or_cargo = command ~ /(^|[[:space:]\/])(rustc|cargo)([[:space:]]|$)/`,
		`go2rust_validation = (rust_or_cargo && index(command, repo_root) > 0)`,
		`Rust/Cargo outside go2rust`,
		`awk -v repo_root="$repo_root"`,
		`rust_or_cargo = command ~ /(^|[[:space:]\/])(cargo|rustc)([[:space:]]|$)/`,
		`command ~ /(^|[[:space:]\/])go2rust([[:space:].-]|$)/`,
		`echo "Top CPU processes:"`,
		`echo "Top memory processes:"`,
		`echo "Active go2rust validation processes:"`,
		`echo "Active compiler/validation processes:"`,
		`elif [[ -n "$process_cpu_snapshot" ]]; then`,
		`echo "none found"`,
		`go_test = command ~ /(^|[[:space:]\/])go([[:space:]]|$)/ && command ~ /[[:space:]]test([[:space:]]|$)/`,
		`fixture_or_bats = command ~ /(^|[[:space:]])(\.\/)?(test|go_test|go_vet|self_transpile_check)\.sh([[:space:]]|$)/`,
		`scope = "external compiler"`,
		`echo "Disk usage quick scan:"`,
		`echo "Largest Code workspaces:"`,
		`echo "Largest Code build artifacts:"`,
		`echo "Largest temp paths:"`,
		`Cleanup candidates:`,
		`echo "Active skipped: $active_size across $active_count path(s)"`,
	} {
		if !strings.Contains(script, want) {
			t.Fatalf("cleanup.sh pressure report should expose %q", want)
		}
	}
}

func readBatsWithFixtureRunners(t *testing.T) string {
	t.Helper()
	var combined strings.Builder
	for _, path := range []string{"../tests.bats", "../tests/support/run_fixture.sh", "../tests/support/run_xfail_fixture.sh"} {
		data, err := os.ReadFile(path)
		if err != nil {
			t.Fatalf("ReadFile(%s) error = %v", path, err)
		}
		combined.Write(data)
		combined.WriteString("\n")
	}
	return combined.String()
}

func TestBatsFixtureTimeoutKillsLingeringChildren(t *testing.T) {
	script := readBatsWithFixtureRunners(t)
	if !strings.Contains(script, `TEST_TIMEOUT_KILL_AFTER`) {
		t.Fatalf("tests.bats should expose a kill-after timeout for child processes")
	}
	if !strings.Contains(script, `fixture_timeout()`) ||
		!strings.Contains(script, `fixture_config_value "$test_dir" "test_timeout"`) {
		t.Fatalf("tests.bats should support fixture-specific timeouts from .go2rust.toml")
	}
	if count := strings.Count(script, `timeout -k "$kill_after" "$timeout" bash tests/support/`); count != 2 {
		t.Fatalf("tests.bats should use timeout -k for run_test and run_xfail_test; got %d uses", count)
	}
	if strings.Contains(script, `if ! timeout -k "$kill_after" "$timeout" bash`) {
		t.Fatalf("tests.bats should capture timeout's exit status before branching")
	}
	if count := strings.Count(script, "local exit_code=0\n    if timeout -k"); count != 2 {
		t.Fatalf("tests.bats should run timeout in a status-preserving branch in run_test and run_xfail_test; got %d branches", count)
	}
	if count := strings.Count(script, "else\n        exit_code=$?\n    fi"); count != 2 {
		t.Fatalf("tests.bats should preserve timeout exit status in run_test and run_xfail_test; got %d captures", count)
	}
	if count := strings.Count(script, `if [[ "$exit_code" -eq 124 ]]; then`); count != 2 {
		t.Fatalf("tests.bats should report timeout exit status in run_test and run_xfail_test; got %d checks", count)
	}
	for _, want := range []string{
		`note_fixture_phase()`,
		`report_fixture_timeout()`,
		`export GO2RUST_TEST_PHASE_FILE="$phase_file"`,
		`export GO2RUST_TEST_PHASE_DETAIL_FILE="$phase_detail_file"`,
		`note_fixture_phase "cargo build"`,
		`cargo "${cargo_offline_args[@]}" build >"$cargo_output_file" 2>&1`,
		`note_fixture_phase "cargo run"`,
		`cargo "${cargo_offline_args[@]}" run --quiet --manifest-path "$manifest_path" "${program_args[@]}" >"$cargo_output_file" 2>&1`,
		`Rust compilation failed:`,
		`Rust execution failed:`,
		`report_fixture_timeout "$timeout" "$phase_file" "$phase_detail_file"`,
		`Last phase output:`,
		`Test timed out after $timeout (last phase: $phase)`,
	} {
		if !strings.Contains(script, want) {
			t.Fatalf("tests.bats should report the last fixture phase on timeout; missing %q", want)
		}
	}
}

func TestBatsRunWithPrefixUsesPerTestTempRoot(t *testing.T) {
	data, err := os.ReadFile("../tests.bats")
	if err != nil {
		t.Fatalf("ReadFile(tests.bats) error = %v", err)
	}
	script := string(data)
	for _, want := range []string{
		`local tmp_root="${GO2RUST_TEST_TMP:-${TMPDIR:-/tmp}}"`,
		`mktemp "$tmp_root/go2rust-stdout.XXXXXX"`,
		`mktemp "$tmp_root/go2rust-stderr.XXXXXX"`,
	} {
		if !strings.Contains(script, want) {
			t.Fatalf("run_with_prefix should keep capture files under the per-test temp root; missing %q", want)
		}
	}
}

// runFixtureProcessScript loads the helper functions from tests.bats, which
// the fixture runners share, and runs script in bash.
func runFixtureProcessScript(t *testing.T, fixtureConfig string, script string) (string, error) {
	t.Helper()
	fixtureDir := t.TempDir()
	if err := os.WriteFile(fixtureDir+"/.go2rust.toml", []byte(fixtureConfig), 0o644); err != nil {
		t.Fatalf("WriteFile(.go2rust.toml) error = %v", err)
	}
	prelude := `set -e
source <(awk '/^# BEGIN GENERATED TESTS/ { exit } { print }' ../tests.bats)
`
	cmd := exec.Command("bash", "-c", prelude+script, "bash", fixtureDir, t.TempDir())
	out, err := cmd.CombinedOutput()
	return string(out), err
}

// refusedNonUTF8FileName is the error the temp folder gives for a file name
// that is not valid UTF-8, or nil where such names are accepted.
func refusedNonUTF8FileName(t *testing.T) error {
	t.Helper()
	return os.Mkdir(filepath.Join(t.TempDir(), "\xfa"), 0o755)
}

func TestTestScriptRegistersPromotionsInTheSameRun(t *testing.T) {
	dir := t.TempDir()
	fixture := filepath.Join(dir, "tests", "XFAIL", "sample")
	if err := os.MkdirAll(fixture, 0o755); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(filepath.Join(fixture, "main.go"), []byte("package main"), 0o644); err != nil {
		t.Fatal(err)
	}
	registry := filepath.Join(dir, "tests.bats")
	if err := os.WriteFile(registry, []byte("# BEGIN GENERATED TESTS - DO NOT EDIT\n# END GENERATED TESTS\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	bats := `#!/bin/bash
set -e
grep -q 'run_xfail_test "tests/XFAIL/sample"' tests.bats
mv tests/XFAIL/sample tests/
echo 'ok 1 XFAIL: sample'
`
	if err := os.WriteFile(filepath.Join(dir, "bats"), []byte(bats), 0o755); err != nil {
		t.Fatal(err)
	}
	script, err := filepath.Abs("../test.sh")
	if err != nil {
		t.Fatal(err)
	}
	cmd := exec.Command("bash", script, "-n", "1", "sample")
	cmd.Dir = dir
	cmd.Env = append(os.Environ(), "TMPDIR="+dir, "PATH="+dir+":"+os.Getenv("PATH"), "GO2RUST_TEST_BINARY="+filepath.Join(dir, "bats"), "GO2RUST_TEST_CLEAN_STALE=0")
	if out, err := cmd.CombinedOutput(); err != nil {
		t.Fatalf("test.sh: %v\n%s", err, out)
	}
	got, err := os.ReadFile(registry)
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(got), `run_test "tests/sample"`) || strings.Contains(string(got), "XFAIL") {
		t.Fatalf("tests.bats did not follow the promoted fixture:\n%s", got)
	}
}

func TestTestScriptRunsOneShardOfTheRegisteredTests(t *testing.T) {
	dir := t.TempDir()
	for _, fixture := range []string{"tests/a", "tests/b", "tests/e", "tests/XFAIL/c", "tests/XFAIL/d"} {
		if err := os.MkdirAll(filepath.Join(dir, fixture), 0o755); err != nil {
			t.Fatal(err)
		}
		if err := os.WriteFile(filepath.Join(dir, fixture, "main.go"), []byte("package main"), 0o644); err != nil {
			t.Fatal(err)
		}
	}
	if err := os.WriteFile(filepath.Join(dir, "tests.bats"), []byte("# BEGIN GENERATED TESTS - DO NOT EDIT\n# END GENERATED TESTS\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	bats := `#!/bin/bash
printf '%s\n' "$SHOW_XFAIL_ERRORS" "$@" > bats-arguments
echo 'ok 1 a'
`
	if err := os.WriteFile(filepath.Join(dir, "bats"), []byte(bats), 0o755); err != nil {
		t.Fatal(err)
	}
	script, err := filepath.Abs("../test.sh")
	if err != nil {
		t.Fatal(err)
	}
	for shard, want := range map[string]string{"0/2": "^(a|e|XFAIL: d)$", "1/2": "^(b|XFAIL: c)$"} {
		cmd := exec.Command("bash", script, "-n", "1", "--shard", shard)
		cmd.Dir = dir
		cmd.Env = append(os.Environ(), "TMPDIR="+dir, "PATH="+dir+":"+os.Getenv("PATH"), "GO2RUST_TEST_BINARY="+filepath.Join(dir, "bats"), "GO2RUST_TEST_CLEAN_STALE=0")
		if out, err := cmd.CombinedOutput(); err != nil {
			t.Fatalf("test.sh --shard %s: %v\n%s", shard, err, out)
		}
		given, err := os.ReadFile(filepath.Join(dir, "bats-arguments"))
		if err != nil {
			t.Fatal(err)
		}
		arguments := strings.Split(strings.TrimSuffix(string(given), "\n"), "\n")
		if arguments[0] != "false" {
			t.Errorf("shard %s reports an expected failure as a failure, as a run of named tests does", shard)
		}
		at := slices.Index(arguments, "--filter")
		if at < 0 || at+1 == len(arguments) || arguments[at+1] != want {
			t.Errorf("shard %s gave bats %q, want the filter %s", shard, arguments, want)
		}
	}
}

func TestFixtureCheckNamesWhatARevisionLacks(t *testing.T) {
	dir := t.TempDir()
	git := func(args ...string) string {
		t.Helper()
		cmd := exec.Command("git", args...)
		cmd.Dir = dir
		cmd.Env = append(os.Environ(), "GIT_CONFIG_GLOBAL="+os.DevNull)
		out, err := cmd.CombinedOutput()
		if err != nil {
			t.Fatalf("git %v: %v: %s", args, err, out)
		}
		return strings.TrimSpace(string(out))
	}
	write := func(path, contents string) {
		t.Helper()
		path = filepath.Join(dir, path)
		if err := os.MkdirAll(filepath.Dir(path), 0o755); err != nil {
			t.Fatal(err)
		}
		if err := os.WriteFile(path, []byte(contents), 0o644); err != nil {
			t.Fatal(err)
		}
	}
	tree := func() string {
		git("add", "-A")
		return git("write-tree")
	}
	git("init", "-q")
	const start = "# BEGIN GENERATED TESTS - DO NOT EDIT\n"
	const end = "# END GENERATED TESTS\n"
	const ordinary = "@test \"sample\" {\n    run_test \"tests/sample\"\n}\n"
	const xfail = "@test \"XFAIL: other\" {\n    run_xfail_test \"tests/XFAIL/other\"\n}\n"
	write("tests.bats", start+ordinary+end)
	for _, file := range []string{"main.go", "main.rs", "Cargo.toml"} {
		write("tests/sample/"+file, file)
	}
	write("tests/XFAIL/other/main.go", "package main")
	missing := tree()
	write("tests/XFAIL/other/main.rs", "fn main() {}")
	write("tests/XFAIL/other/Cargo.toml", "[package]")
	stale := tree()
	write("tests.bats", start+ordinary+"\n"+xfail+end)
	valid := tree()
	git("rm", "--cached", "tests/XFAIL/other/main.rs")
	missingRust := git("write-tree")
	git("add", "tests/XFAIL/other/main.rs")
	git("rm", "--cached", "tests/sample/Cargo.toml")
	missingManifest := git("write-tree")
	write("tests.bats", start+ordinary+"\n"+xfail+"\n"+xfail+end)
	duplicate := tree()
	write("tests.bats", start+ordinary+"\n"+strings.Replace(xfail, "run_xfail_test", "run_test", 1)+end)
	wrongRunner := tree()
	script, err := filepath.Abs("../tools/check_fixtures.py")
	if err != nil {
		t.Fatal(err)
	}
	for _, tt := range []struct {
		rev  string
		want []string
	}{
		{valid, nil},
		{missingRust, []string{"tests/XFAIL/other/main.rs", "./test.sh --transpile-only other"}},
		{missingManifest, []string{"tests/sample/Cargo.toml", "./test.sh --transpile-only sample"}},
		{missing, []string{"tests/XFAIL/other/main.rs", "tests/XFAIL/other/Cargo.toml", "./test.sh --transpile-only other"}},
		{stale, []string{"tests.bats", "./test.sh --transpile-only other"}},
		{duplicate, []string{"tests.bats"}},
		{wrongRunner, []string{"tests.bats"}},
	} {
		cmd := exec.Command("python3", script, tt.rev)
		cmd.Dir = dir
		out, err := cmd.CombinedOutput()
		if (err == nil) != (tt.want == nil) {
			t.Errorf("checking %v: %v: %s", tt.rev, err, out)
		}
		for _, want := range tt.want {
			if !strings.Contains(string(out), want) {
				t.Errorf("missing %q in %s", want, out)
			}
		}
	}
}

func TestFixtureConfigValues(t *testing.T) {
	for _, tt := range []struct {
		config, key, want string
	}{
		{`exit_status = 2`, "exit_status", "2"},
		{`exit_status = "2"`, "exit_status", "2"},
		{"  exit_status=3 # failure", "exit_status", "3"},
		{`controlled_path_lookup = true`, "controlled_path_lookup", "true"},
		{`raw_env_hex = "VALUE=ff" # bytes`, "raw_env_hex", "VALUE=ff"},
		{`test_timeout = '30s'`, "test_timeout", "30s"},
		{`source_stdlib_packages = "go/ast,go/types"`, "source_stdlib_packages", "go/ast,go/types"},
		{`exit_status_extra = "9"`, "exit_status", ""},
	} {
		out, err := runFixtureProcessScript(t, tt.config, `fixture_config_value "$1" `+tt.key)
		if err != nil || strings.TrimSuffix(out, "\n") != tt.want {
			t.Errorf("reading %s from %q got %q, %v, want %q", tt.key, tt.config, out, err, tt.want)
		}
	}
}

func TestFixtureProcessSkipsWhereNonUTF8FileNamesAreRefused(t *testing.T) {
	refused := refusedNonUTF8FileName(t)
	script := `export GO2RUST_TEST_PHASE_FILE="$1/phase"
if (prepare_fixture_process "$1" "$2"); then
    echo prepared
elif [[ $? -eq $GO2RUST_TEST_SKIP_STATUS ]]; then
    echo "skipped: $(cat "$GO2RUST_TEST_PHASE_FILE")"
fi
ls -A "$2"
`
	out, err := runFixtureProcessScript(t, `non_utf8_file_names = "true"`, script)
	if err != nil {
		t.Fatalf("fixture process script failed: %v\n%s", err, out)
	}
	if refused == nil {
		if out != "prepared\n" {
			t.Fatalf("where non-UTF-8 names are accepted, prepare_fixture_process should go on and leave no probe behind; output = %q", out)
		}
		return
	}
	if !strings.HasPrefix(out, "skipped: this filesystem refuses file names that are not valid UTF-8 (") {
		t.Fatalf("where non-UTF-8 names are refused (%v), prepare_fixture_process should end with the skip status and say why; output = %q", refused, out)
	}
}

func TestAFixturesTimeLimitCountsOnlyTheProgramsRun(t *testing.T) {
	out, err := runFixtureProcessScript(t, `test_timeout = "1s"`, `sleep 2
run_fixture_process "$1" echo quick
status=0
run_fixture_process "$1" sleep 20 || status=$?
echo "status $status"
`)
	if want := "quick\nThe program was still running after 1s\nstatus 124\n"; err != nil || out != want {
		t.Fatalf("output = %q, %v, want %q", out, err, want)
	}
}

func TestFixtureProcessGivesProgramsRawBytes(t *testing.T) {
	if err := refusedNonUTF8FileName(t); err != nil {
		t.Skipf("this filesystem refuses file names that are not valid UTF-8: %v", err)
	}
	config := `raw_env_hex = "GO2RUST_BAD=fa41"
raw_argv_hex = "fb42"
raw_cwd_hex = "fc43"
raw_cwd_entry_hex = "fd44"
raw_cwd_symlink_hex = "fe45=fd44"
`
	script := `prepare_fixture_process "$1" "$2"
run_fixture_process "$1" /bin/sh -c '
printf "%s" "$GO2RUST_BAD" | od -An -tx1
basename "$(pwd -P)" | od -An -tx1
ls | od -An -tx1
readlink "$(printf "\376E")" | od -An -tx1
' sh
printf "%s" "$GO2RUST_TEST_RAW_ARG" | od -An -tx1
`
	out, err := runFixtureProcessScript(t, config, script)
	if err != nil {
		t.Fatalf("fixture process script failed: %v\n%s", err, out)
	}
	got := strings.Fields(out)
	want := strings.Fields(`fa 41
63 77 64 2d fc 43 0a
fd 44 0a fe 45 0a
fd 44 0a
fb 42`)
	if strings.Join(got, " ") != strings.Join(want, " ") {
		t.Fatalf("fixture process bytes = %q, want %q", got, want)
	}
}

func TestFixtureProcessRejectsBytesNoProcessCanHold(t *testing.T) {
	for _, config := range []string{
		`raw_env_hex = "GO2RUST_BAD=fa0041"`,
		`raw_env_hex = "GO2RUST_BAD"`,
		`raw_env_hex = "1BAD=41"`,
		`raw_argv_hex = "4"`,
		`raw_argv_hex = "zz"`,
		`raw_cwd_hex = "412f42"`,
		`raw_cwd_entry_hex = "41"`,
		"raw_cwd_hex = \"41\"\nraw_cwd_symlink_hex = \"4142\"",
	} {
		out, err := runFixtureProcessScript(t, config, `prepare_fixture_process "$1" "$2"`)
		if err == nil || !strings.Contains(out, "Invalid raw_") {
			t.Fatalf("prepare_fixture_process accepted %q: err=%v output=%q", config, err, out)
		}
	}
}

func TestTestScriptIsolatesThreadExhaustion(t *testing.T) {
	dir := t.TempDir()
	for _, fixture := range []string{"tests/a", "tests/b", "tests/XFAIL/stress"} {
		if err := os.MkdirAll(filepath.Join(dir, fixture), 0o755); err != nil {
			t.Fatal(err)
		}
		if err := os.WriteFile(filepath.Join(dir, fixture, "main.go"), []byte("package main"), 0o644); err != nil {
			t.Fatal(err)
		}
	}
	for name, text := range map[string]string{
		"tests.bats":                       "# BEGIN GENERATED TESTS - DO NOT EDIT\n# END GENERATED TESTS\n",
		"tests/XFAIL/stress/.go2rust.toml": "test_alone = true\n",
		"parallel":                         "#!/bin/bash\nexit 1\n",
		"bats": `#!/bin/bash
set -eu
mode=alone
filter=.
: > batch
previous=""
for arg; do
    [[ "$previous" != --filter ]] || filter=$arg
    previous=$arg
    [[ "$arg" != -j ]] || mode=parallel
    if [[ "$arg" == *.bats ]]; then
        awk -F '"' -v mode="$mode" -v filter="$filter" '/^@test / && $2 ~ filter { print mode, $2 }' "$arg" >> batch
    fi
done
[[ -s batch ]] || exit 2
cat batch >> runs
echo "ok 1 test"
[[ "$mode" != "$FAIL_BATCH" ]]
`,
	} {
		if err := os.WriteFile(filepath.Join(dir, name), []byte(text), 0o755); err != nil {
			t.Fatal(err)
		}
	}
	script, err := filepath.Abs("../test.sh")
	if err != nil {
		t.Fatal(err)
	}
	const all = "parallel a\nparallel b\nalone XFAIL: stress\n"
	for _, tc := range []struct{ shard, fail, want string }{
		{"", "", all}, {"", "alone", all}, {"", "parallel", all},
		{"0/2", "", "parallel a\nalone XFAIL: stress\n"},
		{"1/2", "", "parallel b\n"},
		{"2/3", "", "alone XFAIL: stress\n"},
	} {
		if err := os.WriteFile(filepath.Join(dir, "runs"), nil, 0o644); err != nil {
			t.Fatal(err)
		}
		cmd := exec.Command("bash", script, "-n", "2")
		if tc.shard != "" {
			cmd.Args = append(cmd.Args, "--shard", tc.shard)
		}
		cmd.Dir = dir
		cmd.Env = append(os.Environ(), "TMPDIR="+dir, "PATH="+dir+":"+os.Getenv("PATH"), "GO2RUST_TEST_BINARY="+filepath.Join(dir, "bats"), "GO2RUST_TEST_CLEAN_STALE=0", "FAIL_BATCH="+tc.fail)
		if out, err := cmd.CombinedOutput(); (err == nil) != (tc.fail == "") {
			t.Fatalf("%+v: %v\n%s", tc, err, out)
		}
		runs, err := os.ReadFile(filepath.Join(dir, "runs"))
		if err != nil {
			t.Fatal(err)
		}
		if string(runs) != tc.want {
			t.Fatalf("runs: %s", runs)
		}
	}
}
