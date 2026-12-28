package main

import (
	"os"
	"os/exec"
	"path/filepath"
	"runtime"
	"slices"
	"strings"
	"testing"
)

var everyUnix = []string{"darwin/amd64", "darwin/arm64", "linux/amd64", "linux/arm64"}

func translateReporting(t *testing.T, files map[string]string, targets []string) (caches []string, reported string, err error) {
	t.Helper()
	dir := t.TempDir()
	src := filepath.Join(dir, "src")
	if err := os.MkdirAll(src, 0o755); err != nil {
		t.Fatal(err)
	}
	files["go.mod"] = "module program\n\ngo 1.27\n"
	for name, text := range files {
		if err := os.WriteFile(filepath.Join(src, name), []byte(text), 0o644); err != nil {
			t.Fatal(err)
		}
	}
	report, err := os.Create(filepath.Join(dir, "stderr"))
	if err != nil {
		t.Fatal(err)
	}
	stderr := os.Stderr
	os.Stderr = report
	err = run(src, filepath.Join(dir, "out"), "../../rt", filepath.Join(dir, "cache"), targets, true)
	os.Stderr = stderr
	report.Close()
	text, readErr := os.ReadFile(report.Name())
	if readErr != nil {
		t.Fatal(readErr)
	}
	crates, _ := filepath.Glob(filepath.Join(dir, "cache", "go*", "*", "Cargo.toml"))
	for _, crate := range crates {
		caches = append(caches, filepath.Base(filepath.Dir(filepath.Dir(crate))))
	}
	return slices.Compact(caches), string(text), err
}

func wantCacheFor(t *testing.T, made, targets []string) {
	t.Helper()
	want := filepath.Base(cacheFor("", targets, parseBuildFlags("")))
	if !slices.Equal(made, []string{want}) {
		t.Errorf("translated into %v, want only %s", made, want)
	}
}

func wantReport(t *testing.T, reported string, parts ...string) {
	t.Helper()
	for _, part := range parts {
		if !strings.Contains(reported, part) {
			t.Errorf("the report does not say %q:\n%s", part, reported)
		}
	}
}

func TestAUnixProgramLeavesOutWindows(t *testing.T) {
	made, reported, err := translateReporting(t, map[string]string{
		"main.go":    "package main\n\nfunc main() { println(signal()) }\n",
		"signals.go": "package main\n\nimport \"syscall\"\n\nfunc signal() bool {\n\treturn syscall.Kill(syscall.Getpid(), 0) == nil\n}\n",
	}, nil)
	if err != nil {
		t.Fatal(err)
	}
	wantCacheFor(t, made, everyUnix)
	wantReport(t, reported, "  windows: ", "signals.go:6:17: undefined: syscall.Kill\n", "-targets windows/amd64,windows/arm64")
	if strings.Count(reported, "syscall.Kill") != 1 {
		t.Errorf("the reason is given more than once:\n%s", reported)
	}
}

func TestAWindowsProgramLeavesOutMacAndLinux(t *testing.T) {
	made, reported, err := translateReporting(t, map[string]string{
		"main.go":           "package main\n\nfunc main() { println(system) }\n",
		"system_windows.go": "package main\n\nconst system = \"windows\"\n",
	}, nil)
	if err != nil {
		t.Fatal(err)
	}
	wantCacheFor(t, made, []string{"windows/amd64", "windows/arm64"})
	wantReport(t, reported, "  darwin: ", "  linux: ", "main.go:3:23: undefined: system\n", "-targets "+strings.Join(everyUnix, ","))
}

func TestAProgramForOneProcessorNamesTheOther(t *testing.T) {
	made, reported, err := translateReporting(t, map[string]string{
		"main.go":            "package main\n\nfunc main() { println(processor) }\n",
		"processor_amd64.go": "package main\n\nconst processor = \"amd64\"\n",
		"processor_other.go": "//go:build !amd64 && !windows\n\npackage main\n\nconst processor = \"other\"\n",
	}, nil)
	if err != nil {
		t.Fatal(err)
	}
	wantCacheFor(t, made, []string{"darwin/amd64", "darwin/arm64", "linux/amd64", "linux/arm64", "windows/amd64"})
	wantReport(t, reported, "  windows/arm64: ", "-targets windows/arm64")
}

func TestAPackageWithoutFilesForASystemLeavesItOut(t *testing.T) {
	made, reported, err := translateReporting(t, map[string]string{
		"main.go": "//go:build unix\n\npackage main\n\nfunc main() {}\n",
	}, nil)
	if err != nil {
		t.Fatal(err)
	}
	wantCacheFor(t, made, everyUnix)
	wantReport(t, reported, "  windows: ", "build constraints exclude all Go files")
}

func TestAPackageOfOnlyTestsHasNothingToBuild(t *testing.T) {
	files := map[string]string{
		"go.mod":       "module program\n\ngo 1.27\n",
		"main_test.go": "package main\n\nimport \"testing\"\n\nfunc TestNothing(*testing.T) {}\n",
	}
	want := "program has no packages that Go builds"
	if _, _, err := translateReporting(t, files, nil); err == nil || err.Error() != want {
		t.Errorf("into a shared cache: %v, want %s", err, want)
	}
	if err := runWhole(filesIn(t, files), filepath.Join(t.TempDir(), "out"), "", nil, false, true); err == nil || err.Error() != want {
		t.Errorf("into an output of its own: %v, want %s", err, want)
	}
}

func TestANamedSystemThatFailsStops(t *testing.T) {
	made, reported, err := translateReporting(t, map[string]string{
		"main.go": "package main\n\nimport \"syscall\"\n\nfunc main() {\n\tsyscall.Kill(1, 0)\n\tsyscall.Getpgrp()\n}\n",
	}, []string{"linux/amd64", "windows/amd64"})
	if err == nil || !strings.Contains(err.Error(), "windows/amd64") || strings.Contains(err.Error(), "linux") {
		t.Errorf("a named system the program does not compile for: %v", err)
	}
	wantReport(t, reported, "main.go:6:10: undefined: syscall.Kill\n", "main.go:7:10: undefined: syscall.Getpgrp\n")
	if len(made) != 0 {
		t.Errorf("translated into %v", made)
	}
}

func TestAProgramThatCompilesNowhereStops(t *testing.T) {
	made, reported, err := translateReporting(t, map[string]string{
		"main.go": "package main\n\nfunc main() { println(nothing) }\n",
	}, nil)
	if err == nil || !strings.Contains(err.Error(), "any system") {
		t.Errorf("a program that compiles for no system: %v", err)
	}
	if strings.Count(reported, "main.go:3:23: undefined: nothing\n") != 1 {
		t.Errorf("Go's error is not given once:\n%s", reported)
	}
	if len(made) != 0 {
		t.Errorf("translated into %v", made)
	}
}

func TestRustForOtherSystemsRefusesToBuildHere(t *testing.T) {
	here := runtime.GOOS + "/" + runtime.GOARCH
	elsewhere := slices.DeleteFunc(slices.Clone(everyTarget), func(target string) bool { return target == here })
	otherProcessor := elsewhere[slices.IndexFunc(elsewhere, func(target string) bool { return strings.HasPrefix(target, runtime.GOOS+"/") })]
	otherSystem := elsewhere[slices.IndexFunc(elsewhere, func(target string) bool { return !strings.HasPrefix(target, runtime.GOOS+"/") })]
	built := t.TempDir()
	check := func(source string, targets []string) string {
		dir := t.TempDir()
		for name, text := range map[string]string{"go.mod": "module program\n\ngo 1.27\n", "main.go": source} {
			if err := os.WriteFile(filepath.Join(dir, name), []byte(text), 0o644); err != nil {
				t.Fatal(err)
			}
		}
		out := filepath.Join(dir, "out")
		if err := run(dir, out, "../../rt", filepath.Join(dir, "cache"), targets, true); err != nil {
			t.Fatal(err)
		}
		cmd := exec.Command("cargo", "check", "--jobs", "2", "--target-dir", built)
		cmd.Dir = out
		said, err := cmd.CombinedOutput()
		if err == nil {
			t.Errorf("the Rust for %v builds on %s", targets, here)
		}
		return string(said)
	}
	const small = "package main\n\nfunc main() { println(1) }\n"
	const large = "package main\n\nimport (\n\t\"fmt\"\n\t\"os\"\n\t\"syscall\"\n)\n\nfunc main() { fmt.Println(os.Getpid(), syscall.Getpagesize()) }\n"
	for _, c := range []struct {
		source  string
		targets []string
	}{
		{small, elsewhere},
		{small, []string{otherProcessor}},
		{small, []string{otherSystem}},
		{large, []string{otherProcessor}},
		{large, []string{otherSystem}},
	} {
		said := check(c.source, c.targets)
		wantReport(t, said, "this Rust was translated only for "+strings.Join(c.targets, ", ")+", so it does not build for this system")
		if errors := strings.Count(said, "\nerror: ") + strings.Count(said, "\nerror["); errors != 2 {
			t.Errorf("for %v, cargo gives %d errors, not one and that the crate does not compile:\n%s", c.targets, errors, said)
		}
	}
}

func TestRustForEverySystemSaysNothingOfIt(t *testing.T) {
	if got := onlyFor(everyTarget, "go_internal_runtime_sys", "text"); got != "text" {
		t.Errorf("a crate for every system: %s", got)
	}
}
