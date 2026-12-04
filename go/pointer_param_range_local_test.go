package main

import (
	"path/filepath"
	"strings"
	"testing"
)

// A function that only ranges over its pointer parameter keeps it local, so
// &grid[1] passed to it goes through a cell that takes the element in and
// back, as for one that indexes it; the GoArrayElemPtr itself was passed to
// the *Row parameter and didn't build (#650).
func TestRangeOverPointerParameterKeepsItLocal(t *testing.T) {
	tempDir := t.TempDir()
	writeTestFile(t, filepath.Join(tempDir, "go.mod"), "module example.com/rangeparam\n\ngo 1.22\n")
	writeTestFile(t, filepath.Join(tempDir, "main.go"), `package main

import "fmt"

type Row [4]int

func sum(r *Row) int {
	n := 0
	for _, v := range r {
		n += v
	}
	return n
}

func main() {
	var grid [2]Row
	grid[1][2] = 5
	total := sum(&grid[1])
	fmt.Println(total)
}
`)
	generator := NewProjectGenerator([]string{filepath.Join(tempDir, "main.go")})
	if err := generator.Generate(); err != nil {
		t.Fatalf("Generate() error = %v", err)
	}
	rust := mustReadFile(t, filepath.Join(tempDir, "main.rs"))
	if !strings.Contains(rust, "let mut total = { let __elem_ptr_0 = Some(GoArrayElemPtr::new(") {
		t.Fatalf("&grid[1] should go through a local cell:\n%s", rust)
	}
	if strings.Contains(rust, "sum(GoArrayElemPtr::new(") {
		t.Fatalf("the element pointer should not be passed to *Row:\n%s", rust)
	}
}
