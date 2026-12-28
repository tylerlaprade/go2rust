package main

import (
	"fmt"
	"go/token"
	"io"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"testing"

	"golang.org/x/text/unicode/norm"

	"go2rust/rules"
)

// TestOutputIsDeterministic translates one package several times. The
// loader parses a package's files concurrently, so token.Pos differs
// between runs; nothing in the output may depend on it.
func TestOutputIsDeterministic(t *testing.T) {
	src, _ := filepath.Abs("testdata/determinism")
	var first string
	for i := 0; i < 4; i++ {
		tmp := t.TempDir()
		out := filepath.Join(tmp, "out")
		if err := run(src, out, "", filepath.Join(tmp, "cache"), everyTarget, true); err != nil {
			t.Fatal(err)
		}
		if first == "" {
			first = out
			continue
		}
		sameFiles(t, first, out, "repeated translation")
		sameFiles(t, out, first, "repeated translation")
	}
}

func TestATranslationRestoresTheCompilerFlagsPositionsNeed(t *testing.T) {
	src, err := filepath.Abs("testdata/determinism")
	if err != nil {
		t.Fatal(err)
	}
	tmp := t.TempDir()
	out := filepath.Join(tmp, "out")
	translate := func() string {
		t.Helper()
		if err := run(src, out, "", filepath.Join(tmp, "cache"), everyTarget, true); err != nil {
			t.Fatal(err)
		}
		held, err := os.ReadFile(filepath.Join(out, ".cargo", "config.toml"))
		if err != nil {
			t.Fatal(err)
		}
		return string(held)
	}
	first := translate()
	if !strings.Contains(first, "mergefunc") {
		t.Fatalf("the flags don't stop the compiler merging functions:\n%s", first)
	}
	if err := os.WriteFile(filepath.Join(out, ".cargo", "config.toml"), []byte("[build]\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	if again := translate(); again != first {
		t.Fatalf("a second translation left the flags as:\n%s", again)
	}
}

var savedForTests string

func TestMain(m *testing.M) {
	if goTool, shim := os.LookupEnv("GO2RUST_TEST_GO"); shim && strings.TrimSuffix(filepath.Base(os.Args[0]), ".exe") == "go" {
		os.Exit(olderGo(goTool))
	}
	log, shim := os.LookupEnv("GO2RUST_TEST_RUSTFMT")
	if !shim {
		dir, err := os.MkdirTemp("", "go2rust-saved-")
		if err != nil {
			panic(err)
		}
		savedForTests = dir
		status := m.Run()
		if err := os.RemoveAll(dir); err != nil {
			panic(err)
		}
		os.Exit(status)
	}
	if len(os.Args) == 2 && os.Args[1] == "--version" {
		fmt.Println("rustfmt")
		return
	}
	if log == "" {
		os.Exit(1)
	}
	f, err := os.OpenFile(log, os.O_CREATE|os.O_APPEND|os.O_WRONLY, 0o600)
	if err != nil {
		panic(err)
	}
	defer f.Close()
	if info, err := os.Stat(os.Args[4]); err != nil || !info.Mode().IsRegular() {
		fmt.Fprintln(os.Stderr, "expected a regular rustfmt config at", os.Args[4])
		os.Exit(1)
	}
	files := os.Args[5:]
	if len(files) == 0 {
		files = []string{"stdin"}
		if _, err := io.Copy(os.Stdout, os.Stdin); err != nil {
			panic(err)
		}
	}
	if _, err := fmt.Fprintln(f, strings.Join(files, "\n")); err != nil {
		panic(err)
	}
}

func rustfmtForTest(t *testing.T, log string) string {
	t.Helper()
	t.Setenv("GO2RUST_TEST_RUSTFMT", log)
	return standInFor(t, "rustfmt")
}

func standInFor(t *testing.T, tool string) string {
	t.Helper()
	exe, err := os.Executable()
	if err != nil {
		t.Fatal(err)
	}
	goTool, err := exec.LookPath("go")
	if err != nil {
		t.Fatal(err)
	}
	body, err := os.ReadFile(exe)
	if err != nil {
		t.Fatal(err)
	}
	dir := t.TempDir()
	if err := os.WriteFile(filepath.Join(dir, tool+filepath.Ext(goTool)), body, 0o755); err != nil {
		t.Fatal(err)
	}
	return dir + string(os.PathListSeparator) + os.Getenv("PATH")
}

func TestRustfmtFormatsEachFileOnce(t *testing.T) {
	tmp := filepath.Join(t.TempDir(), "format tools")
	if err := os.Mkdir(tmp, 0o755); err != nil {
		t.Fatal(err)
	}
	log := filepath.Join(tmp, "formatted")
	t.Setenv("PATH", rustfmtForTest(t, log))
	src, _ := filepath.Abs("testdata/determinism")
	out := filepath.Join(tmp, "out")
	if err := run(src, out, "", filepath.Join(tmp, "cache"), everyTarget, true); err != nil {
		t.Fatal(err)
	}
	b, err := os.ReadFile(log)
	if err != nil {
		t.Fatal(err)
	}
	times := map[string]int{}
	for _, path := range strings.Split(strings.TrimSuffix(string(b), "\n"), "\n") {
		times[path]++
	}
	if times["stdin"] == 0 {
		t.Error("no crate root was formatted from stdin")
	}
	delete(times, "stdin")
	for path, n := range times {
		if base := filepath.Base(path); base == "lib.rs" || base == "main.rs" {
			t.Errorf("rustfmt was given the crate root %s by path, so it formats the root's modules again", path)
		}
		if n != 1 {
			t.Errorf("rustfmt formatted %s %d times", path, n)
		}
	}
}

func TestRustDoesNotFollowThePersonsRustfmtSettings(t *testing.T) {
	src, _ := filepath.Abs("testdata/determinism")
	translate := func(settings string) string {
		tmp := t.TempDir()
		if err := os.WriteFile(filepath.Join(tmp, "rustfmt.toml"), []byte(settings), 0o644); err != nil {
			t.Fatal(err)
		}
		if err := run(src, filepath.Join(tmp, "out"), "", filepath.Join(tmp, "cache"), everyTarget, true); err != nil {
			t.Fatal(err)
		}
		b, err := os.ReadFile(filepath.Join(tmp, "out", "a_go.rs"))
		if err != nil {
			t.Fatal(err)
		}
		return string(b)
	}
	if translate("") != translate("max_width = 40\ntab_spaces = 2\n") {
		t.Error("a rustfmt.toml above the output changed the Rust")
	}
}

func TestModuleNamesAreReserved(t *testing.T) {
	for _, file := range []string{"main.go", "a-b.go", "system_linux.go"} {
		if module := moduleName(file); rules.Ident(module) == module {
			t.Errorf("the module of %s is %s, which a Go name can take", file, module)
		}
	}
}

func TestRustfmtGetsARegularConfigFile(t *testing.T) {
	dir := t.TempDir()
	path := filepath.Join(dir, "main.rs")
	if err := os.WriteFile(path, []byte("fn main() {}\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	t.Setenv("PATH", rustfmtForTest(t, filepath.Join(dir, "log")))
	if err := formatEachFileOnce(rustFormatter().path, dir, "main.rs", []string{path}); err != nil {
		t.Fatal(err)
	}
}

func TestSourceFilesHaveDistinctModuleNames(t *testing.T) {
	names := map[string]string{}
	for _, path := range []string{"x-y.go", "x_y.go", "x.y.go", "x_2dy.go", "__x_2dy.go", "7.go", "v1.2.go", "type.go", "K.go", "\u212a.go"} {
		name := moduleName(path)
		if other, ok := names[name]; ok {
			t.Errorf("%s and %s both become %s", path, other, name)
		}
		if !norm.NFC.IsNormalString(name) {
			t.Errorf("Rust changes the module name %+q for %+q", name, path)
		}
		names[name] = path
		if !token.IsIdentifier(name) || rules.Ident(name) == name {
			t.Errorf("invalid or unprotected module %s for %s", name, path)
		}
	}
}

func TestRelativePathFromALinkedFolderReachesItsTarget(t *testing.T) {
	root := t.TempDir()
	real, runtimeDir := filepath.Join(root, "deep", "er", "real"), filepath.Join(root, "runtime")
	for _, dir := range []string{real, runtimeDir} {
		if err := os.MkdirAll(dir, 0o755); err != nil {
			t.Fatal(err)
		}
	}
	link := filepath.Join(root, "link")
	if err := os.Symlink(real, link); err != nil {
		t.Skip(err)
	}
	want, err := os.Stat(runtimeDir)
	if err != nil {
		t.Fatal(err)
	}
	out := filepath.Join(link, "out")
	rel := relPath(out, runtimeDir)
	if err := os.Mkdir(out, 0o755); err != nil {
		t.Fatal(err)
	}
	got, err := os.Stat(out + string(filepath.Separator) + rel)
	if err != nil || !os.SameFile(got, want) {
		t.Fatalf("%q from %s is not %s: %v", rel, out, runtimeDir, err)
	}
	if again := relPath(out, runtimeDir); again != rel {
		t.Fatalf("the path was %q before the folder existed and %q after", rel, again)
	}
}

func TestAFarPathIsWrittenAsItWasNamed(t *testing.T) {
	root := t.TempDir()
	version, link := filepath.Join(root, "1.0"), filepath.Join(root, "current")
	out := filepath.Join(root, "a", "b", "c", "d", "e", "f")
	for _, dir := range []string{filepath.Join(version, "runtime"), out} {
		if err := os.MkdirAll(dir, 0o755); err != nil {
			t.Fatal(err)
		}
	}
	if err := os.Symlink(version, link); err != nil {
		t.Skip(err)
	}
	named := filepath.Join(link, "runtime")
	if got := relPath(out, named); got != filepath.ToSlash(named) {
		t.Errorf("%q, not %q", got, named)
	}
}
