package main

import (
	"bytes"
	"go/printer"
	"path/filepath"
	"strings"
	"testing"
)

// A package of the program other than main that calls slices and maps gets
// its own copies of them, instantiated, as main does; its calls used the
// stubs, which have no bodies and did not build.
func TestOtherProgramPackagesGetStdlibGenericCopies(t *testing.T) {
	dir := t.TempDir()
	writeTestFile(t, filepath.Join(dir, "go.mod"), "module example.com/copies\n\ngo 1.24\n")
	writeTestFile(t, filepath.Join(dir, "inv", "inv.go"), `package inv

import (
	"maps"
	"slices"
)

type Stock map[string]int

func (s Stock) Names() []string { return slices.Sorted(maps.Keys(s)) }

func Biggest(xs []int) int { return slices.Max(xs) }
`)
	writeTestFile(t, filepath.Join(dir, "main.go"), `package main

import (
	"fmt"

	"example.com/copies/inv"
)

func main() {
	fmt.Println(inv.Stock{"b": 1, "a": 2}.Names(), inv.Biggest([]int{3, 9}))
}
`)
	loader := NewPackageLoader(dir)
	if err := loader.LoadWithDependencies([]string{"."}); err != nil {
		t.Fatalf("LoadWithDependencies() error = %v", err)
	}
	pkg := loader.allPackages["example.com/copies/inv"]
	if pkg == nil {
		t.Fatalf("the inv package was not loaded")
	}
	var buf bytes.Buffer
	for _, file := range pkg.Syntax {
		if err := printer.Fprint(&buf, pkg.Fset, file); err != nil {
			t.Fatalf("printing inv: %v", err)
		}
	}
	src := buf.String()
	for _, want := range []string{"__slices_Sorted__string(", "__maps_Keys__", "__slices_Max__"} {
		if !strings.Contains(src, want) {
			t.Errorf("inv should call its instantiated copy %s:\n%s", want, src)
		}
	}
	if strings.Contains(src, "slices.Sorted(") {
		t.Errorf("inv should not call the slices stub:\n%s", src)
	}
}
