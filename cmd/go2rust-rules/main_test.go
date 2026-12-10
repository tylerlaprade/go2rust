package main

import (
	"os"
	"path/filepath"
	"testing"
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
		if err := run(src, out, "", filepath.Join(tmp, "cache")); err != nil {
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
