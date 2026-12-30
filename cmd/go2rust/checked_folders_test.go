package main

import (
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"slices"
	"strings"
	"testing"
)

func foldersTheTranslatorIsBuiltFrom(t *testing.T) []string {
	t.Helper()
	list := exec.Command("go", "list", "-deps", "-f", "{{if .Module}}{{if .Module.Main}}{{.ImportPath}}{{end}}{{end}}", ".")
	out, err := list.Output()
	if err != nil {
		t.Fatal(err)
	}
	var folders []string
	for _, path := range strings.Fields(string(out)) {
		folders = append(folders, strings.Split(path, "/")[1])
	}
	slices.Sort(folders)
	return slices.Compact(folders)
}

func hasTests(t *testing.T, folder string) bool {
	t.Helper()
	files, err := filepath.Glob(filepath.Join(folder, "*_test.go"))
	if err != nil {
		t.Fatal(err)
	}
	return len(files) > 0
}

func TestEveryFolderOfTheTranslatorIsChecked(t *testing.T) {
	folders := foldersTheTranslatorIsBuiltFrom(t)
	if !slices.Contains(folders, "rules") {
		t.Fatalf("the translator is built from %q, without its rules", folders)
	}
	tested := slices.DeleteFunc(slices.Clone(folders), func(folder string) bool {
		return folder == "cmd" || !hasTests(t, "../../"+folder)
	})
	for _, list := range []struct {
		file, start, names string
		folders            []string
	}{
		{"tools/rules_selfhost.sh", `archive .*`, ` %s\b`, folders},
		{"tools/rules_translator_tests.sh", `go test -c .*`, ` \./%s/go2rust\b`, []string{"cmd"}},
		{"tools/rules_translator_tests.sh", `start packages \. go test .*`, ` \./%s\b`, tested},
		{".github/workflows/ci.yml", `gofmt -l .*`, ` %s\b`, folders},
		{".github/workflows/ci.yml", `go vet .*`, ` \./%s/`, folders},
		{".github/workflows/rules.yml", `paths:\n( +- .*\n)+`, `"%s/`, folders},
		{".github/workflows/rules-mac.yml", `paths:\n( +- .*\n)+`, `"%s/`, folders},
		{".github/workflows/speed.yml", `paths:\n( +- .*\n)+`, `"%s/`, folders},
		{".github/workflows/release.yml", `paths:\n( +- .*\n)+`, `"%s/`, folders},
		{".github/workflows/fresh-crates.yml", `paths:\n( +- .*\n)+`, `"%s/`, folders},
	} {
		text, err := os.ReadFile("../../" + list.file)
		if err != nil {
			t.Fatal(err)
		}
		found := regexp.MustCompile(list.start).FindAllString(strings.ReplaceAll(string(text), "\r\n", "\n"), -1)
		if len(found) == 0 {
			t.Errorf("%s has nothing like %q", list.file, list.start)
		}
		for _, entries := range found {
			for _, folder := range list.folders {
				if !regexp.MustCompile(strings.ReplaceAll(list.names, "%s", folder)).MatchString(entries) {
					t.Errorf("%s does not name %s in %q", list.file, folder, strings.Join(strings.Fields(entries), " "))
				}
			}
		}
	}
}
