package main

import (
	"bytes"
	"go/printer"
	"path/filepath"
	"strings"
	"testing"

	"golang.org/x/tools/go/packages"
)

func printLoadedPackage(t *testing.T, pkg *packages.Package) string {
	t.Helper()
	var buf bytes.Buffer
	for _, file := range pkg.Syntax {
		if err := printer.Fprint(&buf, pkg.Fset, file); err != nil {
			t.Fatalf("printing %s: %v", pkg.PkgPath, err)
		}
		buf.WriteString("\n")
	}
	return buf.String()
}

// A generic function of another package of the program is copied into the
// package that calls it and written for its types, as slices.Index is; as a
// Rust generic its slice of T did not line up with the caller's slice. The
// package keeps the function's Go declaration, for its importers, and
// writes its own calls once per instantiation. A function that reads a
// variable of its package keeps its call and stays generic.
func TestGenericFunctionsOfAnotherPackageAreCopied(t *testing.T) {
	dir := t.TempDir()
	writeTestFile(t, filepath.Join(dir, "go.mod"), "module example.com/progcopies\n\ngo 1.24\n")
	writeTestFile(t, filepath.Join(dir, "util", "util.go"), `package util

func Index[T comparable](xs []T, x T) int {
	for i, v := range xs {
		if v == x {
			return i
		}
	}
	return -1
}

func Last[T any](xs []T) T { return xs[len(xs)-1] }

func LastName(names []string) string { return Last(names) }

var seen int

func Seen[T any](x T) T {
	seen++
	return x
}
`)
	writeTestFile(t, filepath.Join(dir, "main.go"), `package main

import (
	"fmt"

	"example.com/progcopies/util"
)

func main() {
	fmt.Println(util.Index([]string{"a", "b"}, "b"), util.Seen(1), util.LastName([]string{"x"}))
}
`)
	loader := NewPackageLoader(dir)
	if err := loader.LoadWithDependencies([]string{"."}); err != nil {
		t.Fatalf("LoadWithDependencies() error = %v", err)
	}
	loader.monomorphizeMainPackage()
	mainSrc := printLoadedPackage(t, loader.mainPkg)
	if !strings.Contains(mainSrc, "__util_Index__string(") {
		t.Errorf("main should call its copy of util.Index:\n%s", mainSrc)
	}
	if !strings.Contains(mainSrc, "util.Seen(1)") {
		t.Errorf("util.Seen reads a variable of util and keeps its call:\n%s", mainSrc)
	}
	util := loader.allPackages["example.com/progcopies/util"]
	if util == nil {
		t.Fatalf("util was not loaded")
	}
	utilSrc := printLoadedPackage(t, util)
	if !strings.Contains(utilSrc, "Last__string(names)") {
		t.Errorf("util's own call of Last should be written for string:\n%s", utilSrc)
	}
	if !genericOriginalsOnlyForCopies[util.PkgPath]["Index"] || genericOriginalsOnlyForCopies[util.PkgPath]["Seen"] {
		t.Errorf("Index is written only as its copies, and Seen stays generic: %v", genericOriginalsOnlyForCopies[util.PkgPath])
	}
}
