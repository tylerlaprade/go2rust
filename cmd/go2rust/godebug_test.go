package main

import (
	"cmp"
	goversion "go/version"
	"maps"
	"os"
	"os/exec"
	"path/filepath"
	"slices"
	"strings"
	"testing"
)

func TestTheRuntimeHasTheSettingsOfThisGo(t *testing.T) {
	cmd := exec.Command("go", "run", "./tools/godebug-table")
	cmd.Dir = "../.."
	if out, err := cmd.CombinedOutput(); err != nil {
		t.Errorf("%v\n%s", err, out)
	}
}

func filesIn(t *testing.T, files map[string]string) string {
	dir := t.TempDir()
	for name, text := range files {
		file := filepath.Join(dir, name)
		if err := os.MkdirAll(filepath.Dir(file), 0o755); err != nil {
			t.Fatal(err)
		}
		if err := os.WriteFile(file, []byte(text), 0o644); err != nil {
			t.Fatal(err)
		}
	}
	return dir
}

const emptyProgram = "package main\n\nfunc main() {}\n"

func newestGo(t *testing.T) string {
	version, err := askGo(".", "linux/amd64", parseBuildFlags(""), "env", "GOVERSION")
	if err != nil {
		t.Fatal(err)
	}
	return strings.TrimPrefix(goversion.Lang(strings.TrimSpace(version)), "go")
}

func TestAProgramHasTheSettingsGoLinksIn(t *testing.T) {
	newest := newestGo(t)
	changed, err := changedSettings("../../rt")
	if err != nil {
		t.Fatal(err)
	}
	ofNewest := ""
	if len(changed.before(newest)) > 0 {
		ofNewest = newest
	}
	module := func(lines string) string { return "module program\n\n" + lines + "\n" }
	directive := func(setting string) string { return "//go:debug " + setting + "\n" + emptyProgram }
	for _, test := range []struct {
		name        string
		files       map[string]string
		folder      string
		command     string
		environment []string
		version     string
		chosen      string
	}{
		{name: "the newest Go", files: map[string]string{"go.mod": module("go " + newest), "main.go": emptyProgram}, version: ofNewest},
		{name: "Go 1.20", files: map[string]string{"go.mod": module("go 1.20"), "main.go": emptyProgram}, version: "1.20"},
		{name: "a patch release", files: map[string]string{"go.mod": module("go 1.23.4"), "main.go": emptyProgram}, version: "1.23"},
		{name: "a release candidate", files: map[string]string{"go.mod": module("go 1.23rc1"), "main.go": emptyProgram}},
		{name: "a setting beside a release candidate", files: map[string]string{"go.mod": module("go 1.23rc1\n\ngodebug panicnil=1"), "main.go": emptyProgram}, version: changed.newest(), chosen: "panicnil=1"},
		{name: "an old Go", files: map[string]string{"go.mod": module("go 1.5"), "main.go": emptyProgram}, version: "1.5"},
		{name: "no go line", files: map[string]string{"go.mod": module(""), "main.go": emptyProgram}, version: "1.16"},
		{name: "a godebug line", files: map[string]string{"go.mod": module("go 1.20\n\ngodebug panicnil=0"), "main.go": emptyProgram}, version: "1.20", chosen: "panicnil=0"},
		{name: "a setting of the newest Go", files: map[string]string{"go.mod": module("go " + newest + "\n\ngodebug panicnil=1"), "main.go": emptyProgram}, version: newest, chosen: "panicnil=1"},
		{name: "a setting that is the default", files: map[string]string{"go.mod": module("go 1.20\n\ngodebug panicnil=1"), "main.go": emptyProgram}, version: "1.20"},
		{name: "another version's defaults", files: map[string]string{"go.mod": module("go 1.23\n\ngodebug (\n\tdefault=go1.21\n\tpanicnil=1\n)"), "main.go": emptyProgram}, version: "1.21", chosen: "panicnil=1"},
		{name: "a directive", files: map[string]string{"go.mod": module("go 1.23"), "main.go": directive("http2client=0")}, version: "1.23", chosen: "http2client=0"},
		{name: "a directive over a godebug line", files: map[string]string{"go.mod": module("go 1.23\n\ngodebug default=go1.21"), "main.go": directive("default=go1.22")}, version: "1.22"},
		{name: "a directive of another system", files: map[string]string{"go.mod": module("go 1.23"), "main.go": emptyProgram, "other_windows.go": directive("panicnil=1")[:strings.Index(directive("panicnil=1"), "func")]}, version: "1.23"},
		{name: "a command in a folder", files: map[string]string{"go.mod": module("go 1.22"), "cmd/tool/main.go": directive("panicnil=1")}, folder: "cmd/tool", version: "1.22", chosen: "panicnil=1"},
		{name: "a command below the module's folder", files: map[string]string{"go.mod": module("go 1.22"), "cmd/tool/main.go": directive("panicnil=1")}, command: "./cmd/tool", version: "1.22", chosen: "panicnil=1"},
		{name: "a workspace", files: map[string]string{"go.work": "go 1.24\n\nuse ./program\n\ngodebug panicnil=1\n", "program/go.mod": module("go 1.20"), "program/main.go": emptyProgram}, folder: "program", version: "1.24", chosen: "panicnil=1"},
		{name: "a workspace turned off", files: map[string]string{"go.work": "go 1.24\n\nuse ./program\n", "program/go.mod": module("go 1.20"), "program/main.go": emptyProgram}, folder: "program", environment: []string{"GOWORK=off"}, version: "1.20"},
		{name: "another module file", files: map[string]string{"go.mod": module("go 1.23"), "other.mod": module("go 1.20\n\ngodebug panicnil=0"), "main.go": emptyProgram}, environment: []string{"GOFLAGS=-modfile=other.mod"}, version: "1.20", chosen: "panicnil=0"},
		{name: "another module file for a command in a folder", files: map[string]string{"go.mod": module("go 1.23"), "other/go.mod": module("go 1.21"), "cmd/tool/main.go": emptyProgram}, folder: "cmd/tool", environment: []string{"GOFLAGS=-modfile=../../other/go.mod"}, version: "1.21"},
		{name: "another module file for a command below", files: map[string]string{"go.mod": module("go 1.23"), "other/go.mod": module("go 1.21"), "cmd/tool/main.go": emptyProgram}, command: "./cmd/tool", environment: []string{"GOFLAGS=-modfile=other/go.mod"}, version: "1.21"},
		{name: "outside module mode", files: map[string]string{"main.go": emptyProgram}, environment: []string{"GO111MODULE=off"}, version: "1.20"},
	} {
		t.Run(test.name, func(t *testing.T) {
			t.Setenv("GOWORK", "")
			for _, variable := range test.environment {
				name, value, _ := strings.Cut(variable, "=")
				t.Setenv(name, value)
			}
			dir := filepath.Join(filesIn(t, test.files), test.folder)
			build, err := buildFlagsIn(dir)
			if err != nil {
				t.Fatal(err)
			}
			command := cmp.Or(test.command, ".")
			got, err := linkedGodebug(dir, command, "linux/amd64", build, "../../rt")
			if err != nil {
				t.Fatal(err)
			}
			if got.version != test.version || strings.Join(got.chosen, " ") != test.chosen {
				t.Errorf("the settings are Go %s with %q, want Go %s with %q", got.version, got.chosen, test.version, test.chosen)
			}
			listed, err := askGo(dir, "linux/amd64", build, "list", "-f", "{{.DefaultGODEBUG}}", command)
			if err != nil {
				t.Fatal(err)
			}
			settings := changed.before(got.version)
			for _, setting := range got.chosen {
				name, value, _ := strings.Cut(setting, "=")
				settings[name] = value
			}
			var linked []string
			for _, name := range slices.Sorted(maps.Keys(settings)) {
				linked = append(linked, name+"="+settings[name])
			}
			if want := strings.TrimSpace(listed); strings.Join(linked, ",") != want {
				t.Errorf("the program gets %s\nGo links in %s", strings.Join(linked, ","), want)
			}
		})
	}
}

func TestATestProgramGetsTheSettingsOfItsTestFiles(t *testing.T) {
	t.Setenv("GOWORK", "")
	dir := filesIn(t, map[string]string{
		"go.mod":              "module program\n\ngo 1.23\n",
		"main.go":             emptyProgram,
		"inside_test.go":      "//go:debug panicnil=1\npackage main\n",
		"below/below.go":      "package below\n",
		"below/below_test.go": "//go:debug default=go1.21\npackage below_test\n",
		"plain/plain.go":      "package plain\n",
		"plain/plain_test.go": "package plain\n",
	})
	for _, test := range []struct{ folder, program, version, chosen string }{
		{".", "program.test", "1.23", "panicnil=1"},
		{"./below", "program/below.test", "1.21", ""},
		{"./plain", "program/plain.test", "1.23", ""},
	} {
		got, err := testGodebug(dir, test.folder, test.program, "linux/amd64", parseBuildFlags(""), "../../rt")
		if err != nil {
			t.Fatal(err)
		}
		if got.version != test.version || strings.Join(got.chosen, " ") != test.chosen {
			t.Errorf("the tests in %s get Go %s with %q, want Go %s with %q", test.folder, got.version, got.chosen, test.version, test.chosen)
		}
	}
	program, err := linkedGodebug(dir, ".", "linux/amd64", parseBuildFlags(""), "../../rt")
	if err != nil || len(program.chosen) > 0 {
		t.Errorf("the program itself gets %q, %v", program.chosen, err)
	}
}

func TestGoSaysWhyItRefusesAProgram(t *testing.T) {
	t.Setenv("GOFIPS140", "latest")
	dir := filesIn(t, map[string]string{"go.mod": "module program\n\ngo 1.24\n", "main.go": emptyProgram})
	if _, err := linkedGodebug(dir, ".", "linux/amd64", parseBuildFlags(""), "../../rt"); err == nil || !strings.Contains(err.Error(), "cannot use GOFIPS140 with the purego build tag") {
		t.Errorf("the translator says %v", err)
	}
}

func TestMainNamesTheSettingsOfEachSystem(t *testing.T) {
	dir := filesIn(t, map[string]string{
		"go.mod":       "module program\n\ngo " + newestGo(t) + "\n",
		"main.go":      emptyProgram,
		"on_linux.go":  "//go:build linux\n\n//go:debug panicnil=1\npackage main\n",
		"elsewhere.go": "//go:build !linux\n\n//go:debug default=go1.20\npackage main\n",
	})
	out := filepath.Join(dir, "out")
	if err := run(dir, out, "", filepath.Join(dir, "cache"), []string{"darwin/arm64", "linux/amd64"}); err != nil {
		t.Fatal(err)
	}
	text, err := os.ReadFile(filepath.Join(out, "main.rs"))
	if err != nil {
		t.Fatal(err)
	}
	for _, want := range []string{
		"#[cfg(target_os = \"macos\")]\nfn main() {\n    gort::godebug::defaults_of_go(\"1.20\");\n",
		"#[cfg(target_os = \"linux\")]\nfn main() {\n    gort::godebug::defaults_of_go(\"" + newestGo(t) + "\").with(\"panicnil=1\");\n",
	} {
		if !strings.Contains(string(text), want) {
			t.Errorf("a program for two systems lacks\n%s\nin\n%s", want, text)
		}
	}
}

func TestEachCommandOfAModuleHasItsOwnSettings(t *testing.T) {
	src := filesIn(t, map[string]string{
		"go.mod":             "module program\n\ngo 1.22\n",
		"cmd/plain/main.go":  emptyProgram,
		"cmd/chosen/main.go": "//go:debug panicnil=1\n" + emptyProgram,
	})
	out := filepath.Join(t.TempDir(), "out")
	if _, err := printedBy(t, func() error { return runWhole(src, out, savedForTests, oneOfEach[:1], false) }); err != nil {
		t.Fatal(err)
	}
	for command, want := range map[string]string{
		"plain":  "gort::godebug::defaults_of_go(\"1.22\");",
		"chosen": "gort::godebug::defaults_of_go(\"1.22\").with(\"panicnil=1\");",
	} {
		text, err := os.ReadFile(filepath.Join(out, "cmd", command, "main.rs"))
		if err != nil {
			t.Fatal(err)
		}
		if !strings.Contains(string(text), want) {
			t.Errorf("the command %s lacks\n%s\nin\n%s", command, want, text)
		}
	}
}
