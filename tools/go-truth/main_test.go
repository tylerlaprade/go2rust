package main

import (
	"errors"
	"fmt"
	"io"
	"maps"
	"os"
	"os/exec"
	"path/filepath"
	"runtime"
	"slices"
	"strconv"
	"strings"
	"testing"
	"time"

	"go2rust/tools/internal/host"
)

func fixture(t *testing.T, program, expected, settings string) string {
	t.Helper()
	dir := t.TempDir()
	files := map[string]string{
		"go.mod":              "module fixture\n\ngo 1.24\n",
		"main.go":             program,
		"expected_output.txt": expected,
		".go2rust.toml":       settings,
	}
	for name, text := range files {
		if err := os.WriteFile(filepath.Join(dir, name), []byte(text), 0o644); err != nil {
			t.Fatal(err)
		}
	}
	return dir
}

func checkFixture(t *testing.T, dir string) error {
	t.Helper()
	return checker{runs: 2, timeout: 10 * time.Second}.check(dir)
}

func TestExpectedOutputIsComparedByteForByte(t *testing.T) {
	const program = "package main\n\nimport \"fmt\"\n\nfunc main() { fmt.Print(\"one\\ntwo\") }\n"
	if err := checkFixture(t, fixture(t, program, "one\ntwo", "")); err != nil {
		t.Error(err)
	}
	for _, wrong := range []string{"one\ntwo\n", "one\n", "", "one\nTwo"} {
		if checkFixture(t, fixture(t, program, wrong, "")) == nil {
			t.Errorf("a program that prints %q passed with %q expected", "one\ntwo", wrong)
		}
	}
}

func TestMain(m *testing.M) {
	if os.Getenv("GO_TRUTH_ARGUMENT_TEST") == "1" {
		if os.Args[1] == "-program" {
			main()
			os.Exit(0)
		}
		fmt.Printf("%s\n\x00", os.Args[1])
		status, _ := strconv.Atoi(os.Getenv("STATUS"))
		os.Exit(status)
	}
	os.Exit(m.Run())
}

func TestTranslatedProgramIsComparedByteForByte(t *testing.T) {
	const settings = "raw_argv_hex = \"41\"\nexit_status = \"3\"\n"
	t.Setenv("GO_TRUTH_ARGUMENT_TEST", "1")
	t.Setenv("STATUS", "0")
	program, err := os.Executable()
	if err != nil {
		t.Fatal(err)
	}
	check := func(expected, settings string) error {
		return (checker{timeout: 10 * time.Second}).checkTranslated(fixture(t, "", expected, settings), program, "")
	}
	if err := check("A\n\x00", "raw_argv_hex = \"41\"\n"); err != nil {
		t.Error(err)
	}
	for _, wrong := range []string{"A\n", "A\n\x00\n", "A\x00", ""} {
		if check(wrong, "raw_argv_hex = \"41\"\n") == nil {
			t.Errorf("a program that prints %q passed with %q expected", "A\n\x00", wrong)
		}
	}
	if check("A\n\x00", settings) == nil {
		t.Error("a program that ends with status 0 passed with status 3 expected")
	}
	t.Setenv("STATUS", "3")
	if check("A\n\x00", "raw_argv_hex = \"41\"\n") == nil {
		t.Error("a program that ends with status 3 passed with status 0 expected")
	}
}

func TestExitStatusMustMatch(t *testing.T) {
	const program = "package main\n\nfunc main() { panic(\"no\") }\n"
	if err := checkFixture(t, fixture(t, program, "panic: no\n", "exit_status = \"2\"\n")); err != nil {
		t.Error(err)
	}
	if checkFixture(t, fixture(t, program, "panic: no\n", "")) == nil {
		t.Error("a program that ends with status 2 passed with status 0 expected")
	}
}

func TestNativeComparisonRequiresBothAnExplanationAndTheGoBytes(t *testing.T) {
	const input = "package main\nimport \"fmt\"\nfunc main() { fmt.Print(\"A\\n\\x00\") }\n"
	const cfg = "raw_argv_hex = \"41\"\n"
	dir := fixture(t, input, "different\n", cfg)
	name := filepath.Base(dir)
	policy := windowsPolicy{different: map[string]string{}}
	c := checker{runs: 2, timeout: 10 * time.Second, windows: &policy}
	if err := c.check(dir); err == nil || !strings.Contains(err.Error(), windowsOutputList) {
		t.Fatalf("unlisted difference: %v", err)
	}
	policy.different[name] = "native example"
	t.Setenv("GO_TRUTH_ARGUMENT_TEST", "1")
	t.Setenv("STATUS", "0")
	program, err := os.Executable()
	if err != nil {
		t.Fatal(err)
	}
	if err := c.checkTranslated(dir, program, ""); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(filepath.Join(dir, ".go2rust.toml"), []byte("raw_argv_hex = \"42\"\n"), 0o600); err != nil {
		t.Fatal(err)
	}
	if err := c.checkTranslated(dir, program, ""); err == nil || !strings.Contains(err.Error(), "translated program") {
		t.Fatalf("different bytes: %v", err)
	}
	if err := os.WriteFile(filepath.Join(dir, "expected_output.txt"), []byte("A\n\x00"), 0o600); err != nil {
		t.Fatal(err)
	}
	if err := c.check(dir); err == nil || !strings.Contains(err.Error(), "remove it") {
		t.Fatalf("stale exception: %v", err)
	}
}

func TestUnreliableGoRunsOnlyForFixturesThatDifferOnWindows(t *testing.T) {
	dir := fixture(t, "this is not Go\n", "A\n\x00", "raw_argv_hex = \"41\"\n")
	policy := windowsPolicy{different: map[string]string{}}
	c := checker{runs: 1, timeout: 10 * time.Second, windows: &policy, saved: true}
	t.Setenv("GO_TRUTH_ARGUMENT_TEST", "1")
	t.Setenv("STATUS", "0")
	program, err := os.Executable()
	if err != nil {
		t.Fatal(err)
	}
	if err := c.checkTranslated(dir, program, ""); err != nil {
		t.Errorf("the saved output was not used: %v", err)
	}
	if err := os.WriteFile(filepath.Join(dir, "expected_output.txt"), []byte("B\n"), 0o600); err != nil {
		t.Fatal(err)
	}
	if err := c.checkTranslated(dir, program, ""); err == nil || !strings.Contains(err.Error(), "translated program") {
		t.Errorf("a wrong translated program: %v", err)
	}
	policy.different[filepath.Base(dir)] = "native example"
	if err := c.checkTranslated(dir, program, ""); err == nil || !strings.Contains(err.Error(), "does not build") {
		t.Errorf("a listed fixture did not run Go: %v", err)
	}
}

func TestWindowsSkipRequiresTheRecordedGoFailure(t *testing.T) {
	const entry = "undefined: syscall.Kill | uses POSIX signal delivery"
	if err := verifyWindowsSkip("signals", entry, &buildFailure{fmt.Errorf("exit status 1"), "main.go:17: undefined: syscall.Kill"}); err != nil {
		t.Fatal(err)
	}
	for _, err := range []error{nil, fmt.Errorf("go: disk full"), fmt.Errorf("timeout"), fmt.Errorf("panic: undefined: syscall.Kill")} {
		if verifyWindowsSkip("signals", entry, err) == nil {
			t.Fatalf("allowed a skip for %v", err)
		}
	}
	if _, err := windowsDiagnostic("signals", "undefined: syscall.Kill"); err == nil {
		t.Fatal("a compiler diagnostic alone is not a reason")
	}
}

func TestOutputThatVariesFails(t *testing.T) {
	const program = "package main\n\nimport (\n\t\"fmt\"\n\t\"time\"\n)\n\nfunc main() { fmt.Println(time.Now().UnixNano()) }\n"
	err := checkFixture(t, fixture(t, program, "0\n", ""))
	if err == nil || !strings.Contains(err.Error(), "something else on run 2") {
		t.Errorf("got %v", err)
	}
}

func TestProgramThatHangsFails(t *testing.T) {
	const program = "package main\n\nimport \"time\"\n\nfunc main() { time.Sleep(time.Hour) }\n"
	err := checker{runs: 1, timeout: 200 * time.Millisecond}.check(fixture(t, program, "", ""))
	if err == nil || !strings.Contains(err.Error(), "still running") {
		t.Errorf("got %v", err)
	}
}

func TestOnlyATranslatedProgramGetsItsFixturesLimit(t *testing.T) {
	const program = "package main\n\nimport \"time\"\n\nfunc main() { time.Sleep(time.Second) }\n"
	const short = 200 * time.Millisecond
	dir := fixture(t, program, "", "translated_timeout = '60s'\n")
	translated := filepath.Join(t.TempDir(), host.Executable("translated"))
	build := exec.Command("go", "build", "-o", translated, ".")
	build.Dir = dir
	if out, err := build.CombinedOutput(); err != nil {
		t.Fatalf("%v\n%s", err, out)
	}
	if err := (checker{timeout: short}).checkTranslated(dir, translated, ""); err != nil {
		t.Errorf("the translated program does not get its fixture's limit: %v", err)
	}
	for what, err := range map[string]error{
		"Go's program":                checker{runs: 1, timeout: short}.check(dir),
		"a fixture with test_timeout": checker{timeout: short}.checkTranslated(fixture(t, program, "", "test_timeout = '60s'\n"), translated, ""),
	} {
		if err == nil || !strings.Contains(err.Error(), "still running after 200ms") {
			t.Errorf("%s ends with %v", what, err)
		}
	}
}

func TestOneFixtureHasItsOwnLimit(t *testing.T) {
	want := map[string]time.Duration{
		"stacks_that_overflow_at_the_same_moment_end_the_program": 2 * time.Minute,
	}
	got := map[string]time.Duration{}
	for _, pattern := range []string{"../../tests/*/.go2rust.toml", "../../tests/XFAIL/*/.go2rust.toml"} {
		files, err := filepath.Glob(pattern)
		if err != nil || len(files) == 0 {
			t.Fatalf("%s: %v, %v", pattern, files, err)
		}
		for _, file := range files {
			dir := filepath.Dir(file)
			s, err := readSettings(dir)
			if err != nil {
				t.Fatal(err)
			}
			if s.translatedLimit != 0 {
				got[filepath.Base(dir)] = s.translatedLimit
			}
		}
	}
	if !maps.Equal(got, want) {
		t.Errorf("fixtures with a limit of their own: %v, want %v", got, want)
	}
}

func TestAProgramPastItsLimitIsSampledWithItsChildren(t *testing.T) {
	if runtime.GOOS != "darwin" {
		t.Skip("only macOS has sample")
	}
	parent := exec.Command("/bin/sh", "-c", "/bin/sleep 600 & echo $!; wait")
	out, err := parent.StdoutPipe()
	if err != nil {
		t.Fatal(err)
	}
	if err := parent.Start(); err != nil {
		t.Fatal(err)
	}
	var child int
	if _, err := fmt.Fscan(out, &child); err != nil {
		t.Fatal(err)
	}
	var log strings.Builder
	if err := sampleThenKill(parent.Process, t.TempDir(), &log); err != nil {
		t.Fatal(err)
	}
	if _, err := io.ReadAll(out); err != nil {
		t.Fatal(err)
	}
	if err := parent.Wait(); err == nil {
		t.Error("the program was not killed")
	}
	for _, want := range []string{
		"Pages free:",
		fmt.Sprintf("sample of process %d\n", parent.Process.Pid),
		fmt.Sprintf("sample of process %d\n", child),
		"nanosleep",
	} {
		if !strings.Contains(log.String(), want) {
			t.Errorf("the log lacks %q:\n%s", want, log.String())
		}
	}
}

func TestARunPastHalfItsLimitIsReported(t *testing.T) {
	if got := nearTheLimit("quick", 15*time.Second, 30*time.Second); got != "" {
		t.Errorf("a run of half the limit reports %q", got)
	}
	const want = "slow took 21.5 of the 30 seconds a run may take\n"
	if got := nearTheLimit("slow", 21500*time.Millisecond, 30*time.Second); got != want {
		t.Errorf("got %q, want %q", got, want)
	}
}

func TestHarnessSettingsLeaveProgramUnchanged(t *testing.T) {
	dir := fixture(t, "", "", "test_alone = true\ntest_timeout = '30s'\n")
	got, err := readSettings(dir)
	if err != nil {
		t.Fatal(err)
	}
	if got != (settings{}) {
		t.Errorf("harness settings changed the program settings to %+v", got)
	}
}

func TestUnknownSettingFails(t *testing.T) {
	var s settings
	if s.set("raw_umask", "077") == nil {
		t.Error("a setting go-truth does not know was accepted")
	}
}

func TestListsNeedReasons(t *testing.T) {
	entries, problems := parseList("list", "a: because\nb:\nc\na: again\n")
	if len(entries) != 3 || len(problems) != 3 {
		t.Errorf("got entries %v and problems %q", entries, problems)
	}
}

func TestDeletedFixtureMustBeListed(t *testing.T) {
	present := map[string]bool{"kept": true, "moved": true}
	deleted := []string{"moved", "listed", "unlisted"}
	problems := compareRemoved(present, map[string]string{"listed": "r", "kept": "r"}, deleted)
	if len(problems) != 2 || !strings.HasPrefix(problems[0], "unlisted was deleted") || !strings.Contains(problems[1], "kept was never deleted") {
		t.Errorf("got %q", problems)
	}
}

func TestGoReleaseMustMatch(t *testing.T) {
	for _, installed := range []string{"go1.24", "go1.24.13"} {
		if err := matchGo("go1.24", installed); err != nil {
			t.Error(err)
		}
	}
	for _, installed := range []string{"go1.23.9", "go1.25.0", "go1.27.5"} {
		if matchGo("go1.24", installed) == nil {
			t.Errorf("%s was accepted for go1.24", installed)
		}
	}
	if matchGo("go1.24.7", "go1.24.3") == nil {
		t.Error("go1.24.3 was accepted for go1.24.7")
	}
}

func TestShardsCoverEveryFixtureOnce(t *testing.T) {
	fixtures := []string{"a", "b", "c", "d", "e"}
	seen := map[string]int{}
	for _, shard := range []string{"0/3", "1/3", "2/3"} {
		mine, err := part(fixtures, shard)
		if err != nil {
			t.Fatal(err)
		}
		for _, name := range mine {
			seen[name]++
		}
	}
	for _, name := range fixtures {
		if seen[name] != 1 {
			t.Errorf("%s is in %d shards", name, seen[name])
		}
	}
	for _, shard := range []string{"3/3", "-1/3", "x", "0/0"} {
		if _, err := part(fixtures, shard); err == nil {
			t.Errorf("shard %s was accepted", shard)
		}
	}
}

func TestEachRunStartsInACleanCopy(t *testing.T) {
	const program = "package main\n\nimport (\n\t\"fmt\"\n\t\"os\"\n)\n\nfunc main() { fmt.Println(os.Mkdir(\"made\", 0o755)) }\n"
	dir := fixture(t, program, "<nil>\n", "")
	if err := checkFixture(t, dir); err != nil {
		t.Error(err)
	}
	if exists(filepath.Join(dir, "made")) {
		t.Error("the program ran in the fixture's own folder")
	}
}

func TestAFailureOfAnAffectedGoIsTriedAgain(t *testing.T) {
	calls := 0
	printed, err := retried("name", func() ([]byte, error) {
		if calls++; calls < 3 {
			return nil, errors.New("corrupted")
		}
		return []byte("right"), nil
	})
	if err != nil || string(printed) != "right" || calls != 3 {
		t.Errorf("got %q, %v after %d calls", printed, err, calls)
	}
	calls = 0
	if _, err := retried("name", func() ([]byte, error) { calls++; return nil, errors.New("always") }); err == nil || calls != attemptsWithGo {
		t.Errorf("got %v after %d calls", err, calls)
	}
}

func TestOnlyAComparisonWithReliableGoIsRecorded(t *testing.T) {
	path := filepath.Join(t.TempDir(), "live.txt")
	t.Setenv(liveComparisons, path)
	for _, c := range []struct {
		name  string
		saved bool
	}{{"one", false}, {"affected", true}, {"two", false}} {
		if err := (checker{saved: c.saved}).recordLive(c.name); err != nil {
			t.Fatal(err)
		}
	}
	if got, err := os.ReadFile(path); err != nil || string(got) != "one\ntwo\n" {
		t.Errorf("got %q, %v", got, err)
	}
}

func TestExpectedOutputWhereNoFixtureIsReadFails(t *testing.T) {
	root := t.TempDir()
	known := filepath.Join(root, "deeper", "known")
	unread := filepath.Join(root, "deeper", "unread")
	for _, dir := range []string{filepath.Join(root, "plain"), known, unread} {
		if err := os.MkdirAll(dir, 0o755); err != nil {
			t.Fatal(err)
		}
		if err := os.WriteFile(filepath.Join(dir, "expected_output.txt"), nil, 0o644); err != nil {
			t.Fatal(err)
		}
	}
	problems, err := expectedOutputsOutside([]string{known}, root)
	if err != nil {
		t.Fatal(err)
	}
	if len(problems) != 1 || !strings.HasPrefix(problems[0], unread+":") {
		t.Errorf("problems are %q, want one for %s", problems, unread)
	}
}

func TestFixturesDeletedFromFormerFoldersAreFound(t *testing.T) {
	t.Chdir(filepath.Join("..", ".."))
	roots := fixtureRoots
	fixtureRoots = []string{"tests"}
	defer func() { fixtureRoots = roots }()
	deleted, err := deletedFixtures()
	if err != nil {
		t.Fatal(err)
	}
	if !slices.Contains(deleted, "closing_channels") {
		t.Error("closing_channels was deleted from tests/XFAIL and isn't found")
	}
}

func TestTranslatedExitCodes(t *testing.T) {
	bin, err := os.Executable()
	if err != nil {
		t.Fatal(err)
	}
	t.Setenv("GO_TRUTH_ARGUMENT_TEST", "1")
	for _, test := range []struct {
		name, cwd, status, expected string
		want                        int
	}{
		{"matches", "", "0", "A\n\x00", 0},
		{"wrong exit", "", "3", "A\n\x00", 3},
		{"wrong text", "", "0", "A", 3},
		{"no repository", t.TempDir(), "0", "A", 2},
		{"fixed", t.TempDir(), "0", "A\n\x00", 4},
		{"still open", t.TempDir(), "0", "A", 0},
	} {
		t.Run(test.name, func(t *testing.T) {
			program := "package main\nimport \"fmt\"\nfunc main(){fmt.Print(" + strconv.Quote(test.expected) + ")}\n"
			dir := fixture(t, program, test.expected, "raw_argv_hex = \"41\"\n")
			if test.name == "fixed" || test.name == "still open" {
				if out, err := exec.Command("git", "init", "-q", test.cwd).CombinedOutput(); err != nil {
					t.Fatalf("%v: %s", err, out)
				}
				listed := filepath.Base(dir) + ": dev | #1 | incorrect output\n"
				module, err := os.ReadFile(filepath.Join("..", "..", "go.mod"))
				if err != nil {
					t.Fatal(err)
				}
				for name, text := range map[string]string{openList: listed, "go.mod": string(module), windowsOutputList: "", windowsSkipList: ""} {
					path := filepath.Join(test.cwd, name)
					if err := os.MkdirAll(filepath.Dir(path), 0755); err != nil {
						t.Fatal(err)
					}
					if err := os.WriteFile(path, []byte(text), 0644); err != nil {
						t.Fatal(err)
					}
				}
			}
			cmd := exec.Command(bin, "-program", bin, "-profile", "dev", dir)
			cmd.Dir = test.cwd
			cmd.Env = append(cmd.Environ(), "STATUS="+test.status)
			out, err := cmd.CombinedOutput()
			if cmd.ProcessState == nil || cmd.ProcessState.ExitCode() != test.want || test.want == 2 && !strings.Contains(string(out), "could not check") {
				t.Fatalf("want status %d, got %v: %s", test.want, err, out)
			}
		})
	}
}
