package main

import (
	"maps"
	"path/filepath"
	"slices"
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

func TestAReplacedFmtLeavesSharedCratesWhole(t *testing.T) {
	programs := map[string]string{}
	for name, call := range map[string]string{
		"replaced": "fmt.Println(1)",
		"kept":     "fmt.Println(fmt.Errorf(\"e\"))",
	} {
		programs[name] = writeModule(t, map[string]string{
			"go.mod":  "module " + name + "\n\ngo 1.27\n",
			"main.go": "package main\n\nimport \"fmt\"\n\nfunc main() { " + call + " }\n",
		})
	}
	translate := func(root, name string) map[string]string {
		if err := run(programs[name], filepath.Join(root, name), "", filepath.Join(root, "cache"), everyTarget); err != nil {
			t.Fatal(err)
		}
		return readTree(t, filepath.Join(root, "cache"))
	}
	root := t.TempDir()
	fresh := map[string]map[string]string{}
	for name := range programs {
		fresh[name] = translate(filepath.Join(root, "fresh", name), name)
		text := readTree(t, filepath.Join(root, "fresh", name, name))["main_go.rs"]
		if printer := strings.Contains(text, "use gort::fmt;"); printer != (name == "replaced") {
			t.Fatalf("%s has the wrong fmt:\n%s", name, text)
		}
	}
	for _, order := range [][]string{{"replaced", "kept", "replaced"}, {"kept", "replaced", "kept"}} {
		together := filepath.Join(root, "together", order[0])
		for i, name := range order {
			shared := translate(together, name)
			for _, before := range order[:min(i+1, len(programs))] {
				for _, file := range slices.Sorted(maps.Keys(fresh[before])) {
					if shared[file] != fresh[before][file] {
						t.Errorf("%s: after %s, %s differs from what %s has alone", strings.Join(order, ", "), name, file, before)
					}
				}
			}
		}
	}
}
