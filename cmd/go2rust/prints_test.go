package main

import (
	"path/filepath"
	"strings"
	"testing"
)

func translatedModule(t *testing.T, targets []string, files map[string]string) map[string]string {
	t.Helper()
	files["go.mod"] = "module program\n\ngo 1.27\n"
	src, out := writeModule(t, files), filepath.Join(t.TempDir(), "out")
	if _, err := printedBy(t, func() error { return runWhole(src, out, savedForTests, targets, false) }); err != nil {
		t.Fatal(err)
	}
	return readTree(t, out)
}

func TestAProgramWhoseTypesSettleItsPrintsCarriesNoFmt(t *testing.T) {
	files := translatedModule(t, oneOfEach, map[string]string{
		"main.go": "package main\n\nimport \"fmt\"\n\nfunc main() {\n\tage := map[string]int{\"a\": 1}\n\tfmt.Println(age)\n}\n",
	})
	if text := files["main_go.rs"]; !strings.Contains(text, "use gort::fmt;") || !strings.Contains(text, "fmt::Println(args![age]);") {
		t.Errorf("the program does not print with the runtime:\n%s", text)
	}
	for name := range files {
		if strings.HasPrefix(name, "vendor/go/std/fmt/") || strings.HasPrefix(name, "vendor/go/std/os/") {
			t.Errorf("the output holds %s, which nothing uses", name)
		}
	}
	if _, ok := files["vendor/go/std/internal/runtime/maps/lib.rs"]; !ok {
		t.Error("the output lacks the maps its runtime starts")
	}
}

func TestAPackageSettledOnOneSystemAloneKeepsFmt(t *testing.T) {
	files := translatedModule(t, oneOfEach, map[string]string{
		"main.go":           "package main\n\nimport \"fmt\"\n\nfunc main() { fmt.Println(system()) }\n",
		"system_windows.go": "package main\n\nimport \"fmt\"\n\nfunc system() string { return fmt.Errorf(\"w\").Error() }\n",
		"system_unix.go":    "//go:build unix\n\npackage main\n\nfunc system() string { return \"u\" }\n",
	})
	for _, name := range []string{"main_go.rs", "system_windows_go.rs"} {
		if !strings.Contains(files[name], "use go_fmt as fmt;") {
			t.Errorf("%s does not import fmt:\n%s", name, files[name])
		}
	}
}

func TestEachPackageChoosesItsOwnFmt(t *testing.T) {
	files := translatedModule(t, oneOfEach[:1], map[string]string{
		"main.go":       "package main\n\nimport (\n\tout \"fmt\"\n\n\t\"program/log\"\n)\n\nfunc main() {\n\tout.Println(1)\n\tlog.Any(2)\n}\n",
		"log/log.go":    "package log\n\nimport \"fmt\"\n\nfunc Any(v any) { fmt.Println(v) }\n",
		"blank/none.go": "package blank\n\nimport _ \"fmt\"\n",
	})
	if text := files["main_go.rs"]; !strings.Contains(text, "gort::fmt") || strings.Contains(text, "go_fmt") {
		t.Errorf("the main package does not print with the runtime:\n%s", text)
	}
	if text := files["log/log_go.rs"]; !strings.Contains(text, "use go_fmt as fmt;") {
		t.Errorf("a package that prints an interface does not use fmt:\n%s", text)
	}
	if !strings.Contains(files["vendor/go/std/os/lib.rs"], "runtime_hook::install();") {
		t.Error("os does not take over the runtime's prints")
	}
}
