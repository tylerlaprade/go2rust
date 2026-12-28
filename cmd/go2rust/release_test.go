package main

import (
	"errors"
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"slices"
	"strings"
	"testing"
)

func TestOnlyTheRuntimesReleaseIsAccepted(t *testing.T) {
	for version, ok := range map[string]bool{
		goRelease:                   true,
		goRelease + ".13":           true,
		goRelease + ".5-X:nodwarf5": true,
		goRelease + "0.1":           false,
		"go1.23.4":                  false,
		"go1.26.12":                 false,
		"devel go1.28-abc":          false,
	} {
		err := matchRelease(version)
		if (err == nil) != ok {
			t.Errorf("%s: %v", version, err)
		}
		if err != nil && !strings.Contains(err.Error(), "needs "+goRelease) {
			t.Errorf("%s: the message does not name the release needed: %v", version, err)
		}
	}
}

func TestGoModNamesTheRuntimesRelease(t *testing.T) {
	b, err := os.ReadFile("../../go.mod")
	if err != nil {
		t.Fatal(err)
	}
	for _, line := range strings.Split(string(b), "\n") {
		if version, ok := strings.CutPrefix(line, "go "); ok {
			if err := matchRelease("go" + version); err != nil {
				t.Error(err)
			}
			return
		}
	}
	t.Fatal("go.mod has no go line")
}

func olderGo(goTool string) int {
	if root := os.Getenv("GO2RUST_TEST_ONLY_GO"); root != "" {
		if os.Getenv("GOTOOLCHAIN") != "" {
			fmt.Fprintln(os.Stderr, "go: the toolchain is not available")
			return 1
		}
		fmt.Printf("%s\ngo1.24.0\n", root)
		return 0
	}
	if os.Getenv("GO111MODULE") == "off" {
		fmt.Println("[go1.1 go1.17]")
		return 0
	}
	if slices.Equal(os.Args[1:], []string{"env", "GOROOT", "GOVERSION"}) && os.Getenv("GOTOOLCHAIN") == "" {
		fmt.Print("older\ngo1.1\n")
		return 0
	}
	locate := exec.Command(goTool, "env", "GOROOT")
	locate.Env = append(os.Environ(), "GOROOT=", "GOENV=off")
	root, err := locate.Output()
	if err != nil {
		fmt.Fprintln(os.Stderr, err)
		return 1
	}
	cmd := exec.Command(goTool, os.Args[1:]...)
	cmd.Env = append(os.Environ(), "GOROOT="+strings.TrimSpace(string(root)))
	cmd.Stdin, cmd.Stdout, cmd.Stderr = os.Stdin, os.Stdout, os.Stderr
	if err := cmd.Run(); err != nil {
		var exit *exec.ExitError
		if errors.As(err, &exit) {
			return exit.ExitCode()
		}
		fmt.Fprintln(os.Stderr, err)
		return 1
	}
	return 0
}

func loadProgram(t *testing.T, version, source string) error {
	t.Helper()
	dir := t.TempDir()
	for name, text := range map[string]string{"go.mod": "module example.com/user\n\ngo " + version + "\n", "main.go": source} {
		if err := os.WriteFile(filepath.Join(dir, name), []byte(text), 0o644); err != nil {
			t.Fatal(err)
		}
	}
	translators, _, err := planForTargets(dir, "", t.TempDir(), forLinux, true)
	if err != nil {
		return err
	}
	return translators[0].load()
}

func TestTheLibraryIsCheckedAsTheToolchainGoSwitchedTo(t *testing.T) {
	goTool, err := exec.LookPath("go")
	if err != nil {
		t.Fatal(err)
	}
	t.Setenv("GO2RUST_TEST_GO", goTool)
	path := standInFor(t, "go")
	older := t.TempDir()
	saved := filepath.Join(t.TempDir(), "env")
	if err := os.WriteFile(saved, []byte("GOROOT="+older+"\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	for name, where := range map[string]struct{ root, env string }{
		"no GOROOT":             {"", "off"},
		"an older GOROOT":       {older, "off"},
		"an older GOROOT saved": {"", saved},
	} {
		t.Run(name, func(t *testing.T) {
			t.Setenv("PATH", path)
			t.Setenv("GOROOT", where.root)
			t.Setenv("GOENV", where.env)
			if err := loadProgram(t, "1.27", "package main\n\nimport \"math/rand/v2\"\n\nfunc main() { println(rand.IntN(1)) }\n"); err != nil {
				t.Fatal(err)
			}
		})
	}
}

func TestAModuleKeepsTheRulesOfItsGoVersion(t *testing.T) {
	source := "package main\n\ntype box struct{}\n\nfunc (box) of[T any](v T) T { return v }\n\nfunc main() { println(box{}.of(1)) }\n"
	if err := loadProgram(t, "1.27", source); err != nil {
		t.Fatal(err)
	}
	failed := targetsNotCompiled(loadProgram(t, "1.26", source))
	if len(failed) != 1 || !strings.Contains(strings.Join(failed[0].errs, "\n"), "requires go1.27") {
		t.Fatalf("a module on go 1.26 that declares a generic method gave %v", failed)
	}
}
