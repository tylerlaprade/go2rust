package main

import (
	"os"
	"os/exec"
	"path/filepath"
	"runtime"
	"strings"
	"testing"
)

func TestProgramIsNamedForItsFolder(t *testing.T) {
	taken := map[string]bool{"gort": true, "go_cmp": true}
	for folder, want := range map[string]string{
		"shop":        "shop",
		"go-shop":     "go_shop",
		"go-cmp":      "program_go_cmp",
		"gort":        "program_gort",
		"build":       "program_build",
		"deps":        "program_deps",
		"examples":    "program_examples",
		"incremental": "program_incremental",
		"235":         "program_235",
		"my shop+1":   "my_shop_1",
		"été":         "été",
		"--":          "program___",
	} {
		if got := programName(folder, taken); got != want {
			t.Errorf("a program written in %q is named %q, not %q", folder, got, want)
		}
	}
}

func TestProgramBuildsWhateverItsFolderIsCalled(t *testing.T) {
	dir := t.TempDir()
	for name, text := range map[string]string{"go.mod": "module program\n\ngo 1.27\n", "main.go": "package main\n\nimport \"cmp\"\n\nfunc main() { println(cmp.Compare(1, 2)) }\n"} {
		if err := os.WriteFile(filepath.Join(dir, name), []byte(text), 0o644); err != nil {
			t.Fatal(err)
		}
	}
	for _, folder := range []string{"build", "examples", "go-cmp", "gort", "my shop+1"} {
		out := filepath.Join(dir, folder)
		if err := run(dir, out, "../../rt", filepath.Join(dir, "cache"), []string{runtime.GOOS + "/" + runtime.GOARCH}, true); err != nil {
			t.Fatal(err)
		}
		cmd := exec.Command("cargo", "run", "--quiet", "--jobs", "2", "--target-dir", filepath.Join(dir, "target"))
		cmd.Dir = out
		if said, err := cmd.CombinedOutput(); err != nil || !strings.Contains(string(said), "-1\n") {
			t.Errorf("written in %q: %v\n%s", folder, err, said)
		}
	}
}
