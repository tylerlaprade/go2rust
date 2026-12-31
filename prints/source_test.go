package prints

import (
	"crypto/sha256"
	"fmt"
	"go/scanner"
	"go/token"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"testing"
)

func codeHash(t *testing.T, source []byte) string {
	t.Helper()
	var s scanner.Scanner
	s.Init(token.NewFileSet().AddFile("", -1, len(source)), source, func(at token.Position, problem string) { t.Fatalf("%s: %s", at, problem) }, 0)
	h := sha256.New()
	for {
		_, tok, text := s.Scan()
		if tok == token.EOF {
			return fmt.Sprintf("%x", h.Sum(nil)[:8])
		}
		fmt.Fprintf(h, "%s %q\n", tok, text)
	}
}

func TestThePrinterIsComparedWithTheFmtOfThisGo(t *testing.T) {
	root, err := exec.Command("go", "env", "GOROOT").Output()
	if err != nil {
		t.Fatal(err)
	}
	for file, compared := range map[string]string{
		"fmt/format.go":            "2036e7597f4791f4",
		"fmt/print.go":             "60b31c29dbe89a4a",
		"internal/fmtsort/sort.go": "1f39fe7bf12f3d7b",
	} {
		source, err := os.ReadFile(filepath.Join(strings.TrimSpace(string(root)), "src", filepath.FromSlash(file)))
		if err != nil {
			t.Fatal(err)
		}
		if now := codeHash(t, source); now != compared {
			t.Errorf("Go's %s changed since rt/src/fmt.rs was last compared with it: compare them, add what differs to tests/XFAIL/prints_that_types_settle, then put %q here", file, now)
		}
	}
}

func TestACommentDoesNotChangeTheHash(t *testing.T) {
	plain, commented, changed := codeHash(t, []byte("package p\n\nvar n = 1\n")), codeHash(t, []byte("package p\n\n// n is one.\nvar n = 1 // one\n")), codeHash(t, []byte("package p\n\nvar n = 2\n"))
	if plain != commented || plain == changed {
		t.Errorf("the hashes are %s, %s with comments and %s for other code", plain, commented, changed)
	}
}
