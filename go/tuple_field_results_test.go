package main

import (
	"path/filepath"
	"strings"
	"testing"
)

// A function can return a struct's field among several results as the
// field's own cell, as regexp/syntax's leadingString returns re.Rune.
// Assigning the results to existing variables took each value out of its
// cell, which emptied the field: every literal branch of an alternation
// parsed as empty. A slice variable takes a copy of the header and a map
// variable the map's handle.
func TestTupleResultsLeaveTheFieldsTheyCameFrom(t *testing.T) {
	tempDir := t.TempDir()
	writeTestFile(t, filepath.Join(tempDir, "go.mod"), "module example.com/tuplefields\n\ngo 1.22\n")
	writeTestFile(t, filepath.Join(tempDir, "main.go"), `package main

import "fmt"

type node struct {
	runes []rune
	attrs map[string]int
}

func leading(n *node) ([]rune, int) { return n.runes, len(n.runes) }

func table(n *node) (map[string]int, bool) { return n.attrs, n.attrs != nil }

func main() {
	n := &node{runes: []rune("ab"), attrs: map[string]int{}}
	var s []rune
	var size int
	s, size = leading(n)
	var m map[string]int
	var ok bool
	m, ok = table(n)
	fmt.Println(string(s), size, len(m), ok, string(n.runes))
}
`)
	generator := NewProjectGenerator([]string{filepath.Join(tempDir, "main.go")})
	if err := generator.Generate(); err != nil {
		t.Fatalf("Generate() error = %v", err)
	}
	rust := mustReadFile(t, filepath.Join(tempDir, "main.rs"))
	if !strings.Contains(rust, "let __moved_tmp_0 = (*__tmp_0.borrow()).clone(); *s.borrow_mut() = __moved_tmp_0;") {
		t.Fatalf("a slice result should be copied out of its cell:\n%s", rust)
	}
	if !strings.Contains(rust, " m = __tmp_0;") {
		t.Fatalf("a map result should hand over its handle:\n%s", rust)
	}
}
