package main

import (
	"os"
	"path/filepath"
	"regexp"
	"runtime"
	"slices"
	"strings"
	"testing"

	"go2rust/rules"
)

var varies = []struct {
	pattern *regexp.Regexp
	as      string
}{
	{regexp.MustCompile(`\r\n`), "\n"},
	{regexp.MustCompile(`\b[0-9]+\.[0-9]{2,3}s\b`), "0s"},
	{regexp.MustCompile(`\t *[0-9.]+ ns/op`), "\tns/op"},
	{regexp.MustCompile(`goroutine [0-9]+`), "goroutine N"},
	{regexp.MustCompile(`(?m)^(panic: .*) \[recovered(, repanicked)?\]$`), "$1"},
	{regexp.MustCompile(` \+0x[0-9a-f]+`), ""},
	{regexp.MustCompile(`(?m)^(\S.*)\((\.\.\.|(\{?0x[0-9a-f]+\??(, )?\}?(, )?)+)\)$`), "$1()"},
	{regexp.MustCompile(`(?m)^\t.*[/\\](\w+\.go:[0-9]+)$`), "\t$1"},
}

func withoutWhatVaries(text []byte) string {
	for _, v := range varies {
		text = v.pattern.ReplaceAll(text, []byte(v.as))
	}
	return string(text)
}

func testsPrinted(t *testing.T, dir, name string, args ...string) (stdout string, stderr string, exit int) {
	t.Helper()
	stdout, stderr, exit = printedAndExit(t, dir, name, args...)
	return withoutWhatVaries([]byte(stdout)), stderr, exit
}

func TestCargoTestDoesWhatGoTestDoes(t *testing.T) {
	src, err := filepath.Abs("testdata/tested")
	if err != nil {
		t.Fatal(err)
	}
	out := filepath.Join(t.TempDir(), "out")
	printed, err := printedBy(t, func() error {
		return runWhole(src, out, savedForTests, []string{runtime.GOOS + "/" + runtime.GOARCH}, false)
	})
	if err != nil {
		t.Fatal(err)
	}
	wantReport(t, printed, "the tests of example.com/app/broken were not translated", "mismatched types", "cargo test")
	t.Parallel()
	cargoTest := func(args ...string) (string, string, int) {
		return testsPrinted(t, out, "cargo", append([]string{"test", "--quiet", "--"}, args...)...)
	}
	runs := [][]string{
		{"-v", "./..."},
		{"./setup", "-v", "-run", "Word", "-args", "-word=given", "more"},
		{"-p", "1", "-failfast", "./crashes", "./embedded"},
		{"./onlytests", "./nosuch"},
		{"example.com/app/nosuch/..."},
	}
	if runtime.GOOS != "windows" {
		runs = append(runs, [][]string{
			{"./..."},
			{"./store", "./plain", "-run=^$", "-bench", "New", "-benchtime=10x"},
			{"example.com/app/store", "-run", "Nothing"},
			{"-short", "-skip", "Data|Report", "-count", "2", ".", "./store"},
			{"./embedded", "-list", "."},
			{"./setup", "-run", "Word", "-word", "hi", "-short", "-v"},
			{"-v", "./setup", "-run", "Word", "-short", "-word", "hi"},
			{"./setup", "-v", "-word=hi", "./onlytests", "-short"},
			{"./setup", "-v", "--", "-word=hi"},
			{"./nosuch"},
			{"./nosuch/..."},
			{"./nosuch/...", "./onlytests"},
			{"example.com/app/nosuch/...", "./onlytests"},
		}...)
	}
	for _, args := range runs {
		want, _, wantExit := testsPrinted(t, src, "go", append([]string{"test", "-vet=off", "-count=1"}, args...)...)
		got, failures, exit := cargoTest(args...)
		if got != want {
			t.Errorf("cargo test -- %s printed\n%s\nGo\n%s\n%s", strings.Join(args, " "), got, want, failures)
		}
		if (exit == 0) != (wantExit == 0) {
			t.Errorf("cargo test -- %s exits %d, Go %d", strings.Join(args, " "), exit, wantExit)
		}
	}
	for _, flag := range []string{"-fuzz=New", "-cover", "-race", "-json"} {
		if got, failures, exit := cargoTest("./store", flag); exit == 0 || got != "" || !strings.Contains(failures, "works only with go test") {
			t.Errorf("cargo test -- %s exits %d with %q and %q", flag, exit, got, failures)
		}
	}

	const missing = "looked for files that go2rust does not copy"
	if _, failures, exit := cargoTest("./plain/reads", "-v"); exit != 0 || !strings.Contains(failures, "example.com/app/plain/reads "+missing+", so what it checks can differ from go test: plain/reads/words.txt, plain\n") {
		t.Errorf("a test that passes without its file exits %d with %q", exit, failures)
	}
	if _, failures, _ := cargoTest("./store", "./embedded"); strings.Contains(failures, missing) {
		t.Errorf("tests that read only testdata are reported: %q", failures)
	}

	crates, err := filepath.Glob(filepath.Join(out, "vendor", "go", "tests", "go__example_com_app_embedded_*", "embedded_test_go.lines"))
	if err != nil || len(crates) != 1 {
		t.Fatalf("the crates of the tests of embedded are %v: %v", crates, err)
	}
	if err := os.WriteFile(filepath.Join(filepath.Dir(crates[0]), "lib.rs"), []byte("not Rust\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	if _, failures, exit := printedAndExit(t, out, "cargo", "build"); exit != 0 || strings.Contains(failures, "Compiling gort v") {
		t.Errorf("cargo build after cargo test fails when a test does not compile, or builds the runtime again:\n%s", failures)
	}
	got, _, exit := cargoTest("./embedded", "./onlytests")
	if want := "FAIL\texample.com/app/embedded [build failed]\nok  \texample.com/app/onlytests\t0s\nFAIL\n"; got != want || exit == 0 {
		t.Errorf("when one test does not compile, cargo test exits %d with\n%s", exit, got)
	}
}

func TestWhatATestProgramCallsIsWritten(t *testing.T) {
	out := filepath.Join(t.TempDir(), "out")
	module := writeModule(t, map[string]string{
		"go.mod":       "module program\n\ngo 1.27\n",
		"main.go":      "package main\n\nfunc main() {}\n",
		"main_test.go": "package main\n\nimport \"testing\"\n\nfunc TestNothing(*testing.T) {}\n",
	})
	if _, err := printedBy(t, func() error { return runWhole(module, out, savedForTests, []string{"linux/amd64"}, false) }); err != nil {
		t.Fatal(err)
	}
	written := readTree(t, out)
	for path, name := range rules.CalledByTestPrograms() {
		library, called := false, false
		for file, text := range written {
			library = library || strings.HasPrefix(file, "vendor/go/std/"+path+"/") && declares(text, name)
			called = called || strings.HasPrefix(file, "vendor/go/tests/") && strings.Contains(text, rules.CrateName(path)+"::"+name+"(")
		}
		if !library || !called {
			t.Errorf("%s.%s: in the library %t, called by the tests %t", path, name, library, called)
		}
	}
}

func TestTheTestedPackageIsWrittenOnce(t *testing.T) {
	if runtime.GOOS == "windows" {
		t.Skip("what the translator writes is the same on every system")
	}
	out := filepath.Join(t.TempDir(), "out")
	if _, err := printedBy(t, func() error { return runWhole("testdata/tested", out, savedForTests, oneOfEach, false) }); err != nil {
		t.Fatal(err)
	}
	var files []string
	for name := range readTree(t, out) {
		if strings.HasPrefix(name, "vendor/go/tests/") && strings.HasSuffix(name, ".rs") && !slices.Contains([]string{"lib.rs", "main.rs", "types.rs", "start_packages.rs", "_testmain_go.rs"}, filepath.Base(name)) {
			files = append(files, name)
		}
	}
	if len(files) > 0 {
		t.Errorf("the tests have their own copies of %v", files)
	}
}
