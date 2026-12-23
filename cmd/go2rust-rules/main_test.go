package main

import (
	"go/token"
	"os"
	"path/filepath"
	"strings"
	"testing"

	"go2rust/rules"
)

// TestOutputIsDeterministic translates one package several times. The
// loader parses a package's files concurrently, so token.Pos differs
// between runs; nothing in the output may depend on it.
func TestOutputIsDeterministic(t *testing.T) {
	src, _ := filepath.Abs("testdata/determinism")
	var first map[string]string
	for i := 0; i < 4; i++ {
		tmp := t.TempDir()
		out := filepath.Join(tmp, "out")
		if err := run(src, out, "", filepath.Join(tmp, "cache"), everyTarget); err != nil {
			t.Fatal(err)
		}
		files := map[string]string{}
		entries, err := os.ReadDir(out)
		if err != nil {
			t.Fatal(err)
		}
		for _, e := range entries {
			b, err := os.ReadFile(filepath.Join(out, e.Name()))
			if err != nil {
				t.Fatal(err)
			}
			files[e.Name()] = string(b)
		}
		if first == nil {
			first = files
			continue
		}
		for name, text := range files {
			if first[name] != text {
				t.Fatalf("translation %d wrote a different %s:\n%s\nthe first wrote:\n%s", i+1, name, text, first[name])
			}
		}
	}
}

func TestRustfmtFormatsEachFileOnce(t *testing.T) {
	tmp := t.TempDir()
	log := filepath.Join(tmp, "formatted")
	shim := "#!/bin/sh\nshift 4\nif [ $# -eq 0 ]; then echo stdin >> \"$RUSTFMT_LOG\"; exec cat; fi\nprintf '%s\\n' \"$@\" >> \"$RUSTFMT_LOG\"\n"
	if err := os.WriteFile(filepath.Join(tmp, "rustfmt"), []byte(shim), 0o755); err != nil {
		t.Fatal(err)
	}
	t.Setenv("RUSTFMT_LOG", log)
	t.Setenv("PATH", tmp+string(os.PathListSeparator)+os.Getenv("PATH"))
	src, _ := filepath.Abs("testdata/determinism")
	out := filepath.Join(tmp, "out")
	if err := run(src, out, "", filepath.Join(tmp, "cache"), everyTarget); err != nil {
		t.Fatal(err)
	}
	b, err := os.ReadFile(log)
	if err != nil {
		t.Fatal(err)
	}
	times := map[string]int{}
	for _, path := range strings.Fields(string(b)) {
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
		if err := run(src, filepath.Join(tmp, "out"), "", filepath.Join(tmp, "cache"), everyTarget); err != nil {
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

func TestSourceFilesHaveDistinctModuleNames(t *testing.T) {
	names := map[string]string{}
	for _, path := range []string{"x-y.go", "x_y.go", "x.y.go", "x_2dy.go", "__x_2dy.go", "7.go", "v1.2.go", "type.go"} {
		name := moduleName(path)
		if other, ok := names[name]; ok {
			t.Errorf("%s and %s both become %s", path, other, name)
		}
		names[name] = path
		if !token.IsIdentifier(name) || rules.Ident(name) == name {
			t.Errorf("invalid or unprotected module %s for %s", name, path)
		}
	}
}
