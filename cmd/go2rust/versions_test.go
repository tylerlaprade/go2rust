package main

import (
	"os"
	"path/filepath"
	"regexp"
	"runtime"
	"strings"
	"testing"
)

func TestProjectsCanShareATargetFolder(t *testing.T) {
	outputs := map[string]string{}
	translate := func(word string) {
		src := writeModule(t, map[string]string{
			"lib/go.mod":       "module example.com/lib\n\ngo 1.24\n",
			"lib/lib.go":       "package lib\n\nimport _ \"embed\"\n\n//go:embed word.txt\nvar Word string\n",
			"lib/word.txt":     word,
			"app/go.mod":       "module example.com/app" + word + "\n\ngo 1.24\n\nrequire example.com/lib v0.0.0\n\nreplace example.com/lib => ../lib\n",
			"app/main.go":      "package main\n\nimport \"example.com/lib\"\n\nfunc main() { println(lib.Word) }\n",
			"app/main_test.go": "package main\n\nimport \"testing\"\n\nfunc Test" + word + "(t *testing.T) {}\n",
		})
		outputs[word] = filepath.Join(t.TempDir(), "out")
		if _, err := printedBy(t, func() error {
			return runWhole(filepath.Join(src, "app"), outputs[word], "", []string{runtime.GOOS + "/" + runtime.GOARCH}, false, true)
		}); err != nil {
			t.Fatal(err)
		}
	}
	target := t.TempDir()
	run := func(word string) {
		if _, printed, exit := printedAndExit(t, outputs[word], "cargo", "run", "--quiet", "--target-dir", target); exit != 0 || !strings.HasSuffix(strings.TrimSpace(printed), word) {
			t.Errorf("the program of %s exits %d with %q", word, exit, printed)
		}
	}
	translate("one")
	translate("two")
	run("one")
	run("two")
	translate("three")
	run("three")
	run("one")
	for name, text := range readTree(t, filepath.Join(outputs["one"], "vendor")) {
		if strings.HasSuffix(name, "Cargo.toml") && !strings.Contains(text, everyVersion+"+") {
			t.Errorf("the version in vendor/%s does not say what the package holds", name)
		}
	}
	version := regexp.MustCompile(`(?m)^version = "(.*)"$`)
	versionIn := func(word, folder string) string {
		manifest, err := os.ReadFile(filepath.Join(outputs[word], filepath.FromSlash(folder), "Cargo.toml"))
		if err != nil {
			t.Fatal(err)
		}
		return version.FindStringSubmatch(string(manifest))[1]
	}
	for folder, same := range map[string]bool{"": true, libraryDir + "/gort": true, libraryDir + "/std/errors": true, "vendor/example.com/lib": false, testRunnerDir: false} {
		if one, two := versionIn("one", folder), versionIn("two", folder); (one == two) != same {
			t.Errorf("the versions of the packages in %q are %s and %s", folder, one, two)
		}
	}
}
