package main

import (
	"os"
	"path/filepath"
	"strings"
	"testing"
)

func TestManifestNamesOnlyCratesUsedOnEachTarget(t *testing.T) {
	src := writeModule(t, map[string]string{
		"go.mod":           "module example\n\ngo 1.27\n",
		"main.go":          "package main\nimport \"example/middle\"\nfunc main(){middle.Run()}\n",
		"value_linux.go":   "package main\nimport \"example/middle\"\nvar V = middle.Value()\n",
		"middle/middle.go": "package middle\nimport \"example/base\"\nfunc Run(){}\nfunc Value() base.Value{return 0}\n",
		"base/base.go":     "package base\nimport _ \"example/leaf\"\ntype Value int\n",
		"leaf/leaf.go":     "package leaf\nfunc init(){println(1)}\n",
	})
	out, cache := t.TempDir(), t.TempDir()
	if err := run(src, out, "../../rt", cache, everyTarget, true); err != nil {
		t.Fatal(err)
	}
	manifest := func(dir string) string {
		t.Helper()
		b, err := os.ReadFile(filepath.Join(dir, "Cargo.toml"))
		if err != nil {
			t.Fatal(err)
		}
		return string(b)
	}
	main := manifest(out)
	common, linux, ok := strings.Cut(main, "[target.'cfg(target_os = \"linux\")'.dependencies]\n")
	if !ok || !strings.Contains(linux, "go_example_base = ") || strings.Contains(common, "go_example_base = ") || !strings.Contains(common, "go_example_leaf = ") {
		t.Errorf("the command needs base only on Linux and starts leaf everywhere:\n%s", main)
	}
	library := filepath.Join(cache, goVersion())
	middle := manifest(filepath.Join(library, "go_example_middle"))
	if !strings.Contains(middle, "go_example_base = ") || strings.Contains(middle, "go_example_leaf = ") {
		t.Errorf("middle names only base:\n%s", middle)
	}
	if !strings.Contains(manifest(filepath.Join(library, "go_example_base")), "go_example_leaf = ") {
		t.Error("base lost its import for initialization")
	}
}

func TestManifestRecognizesWholeCrateNames(t *testing.T) {
	below := map[string]string{"time": "a", "time/tzdata": "b", "internal/abi": "c", "fmt": "d"}
	got := namedCrates(below, "use go_time_tzdata as tzdata;", "macro!(go_internal_abi::Type); let not_go_fmt=0;")
	if len(got) != 2 || got["time/tzdata"] != "b" || got["internal/abi"] != "c" {
		t.Errorf("named crates = %v, want time/tzdata and internal/abi", got)
	}
}
