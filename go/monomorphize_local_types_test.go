package main

import (
	"go/token"
	"go/types"
	"strings"
	"testing"
)

func TestLocalTypeArgumentsMoveToPackageLevel(t *testing.T) {
	rs := generateMonomorphizedProject(t, map[string]string{"main.go": `package main

import "fmt"

func Map[T, U any](xs []T, f func(T) U) []U {
	out := make([]U, 0, len(xs))
	for _, x := range xs {
		out = append(out, f(x))
	}
	return out
}

func first() {
	type person struct{ name string }
	fmt.Println(Map([]person{{"a"}}, func(p person) string { return p.name }))
}

func second() {
	type person struct{ x, y int }
	type pair struct{ a, b person }
	fmt.Println(Map([]pair{{person{1, 2}, person{3, 4}}}, func(p pair) int { return p.b.y }))
	fmt.Printf("%T\n", person{})
}

func main() {
	first()
	second()
}
`})["main.rs"]

	for _, want := range []string{
		"pub struct person {",
		"pub struct person_1 {",
		"pub struct pair {",
		"pub fn map__person__string(",
		"pub fn map__pair__int(",
	} {
		if !strings.Contains(rs, want) {
			t.Fatalf("a local type argument should be moved to package level and instantiated, missing %q:\n%s", want, rs)
		}
	}
	if strings.Contains(rs, "pub fn map<") {
		t.Fatalf("no generic declaration should stay a Rust generic:\n%s", rs)
	}
	if !strings.Contains(rs, `"main.person"`) || strings.Contains(rs, `"main.person_1"`) {
		t.Fatalf("%%T of the renamed local type should still print main.person:\n%s", rs)
	}
}

func TestLocalTypeUsingALocalConstantStaysInItsFunction(t *testing.T) {
	rs := generateMonomorphizedProject(t, map[string]string{"main.go": `package main

import "fmt"

func First[T any](xs []T) T { return xs[0] }

func main() {
	const n = 2
	type grid [n]int
	fmt.Println(First([]grid{{1, 2}}))
}
`})["main.rs"]

	if strings.Contains(rs, "first__grid") {
		t.Fatalf("a local type whose declaration uses a local constant can't move, so nothing should be instantiated with it:\n%s", rs)
	}
}

func TestLocalTypeIsNotRenamedWhereItIsEmbedded(t *testing.T) {
	rs := generateMonomorphizedProject(t, map[string]string{"main.go": `package main

import "fmt"

type X int

func Id[T any](v T) T { return v }

func main() {
	type X string
	type S struct{ X }
	s := Id(S{"a"})
	fmt.Printf("%#v\n", s)
}
`})["main.rs"]

	if strings.Contains(rs, "X_1") {
		t.Fatalf("renaming X would rename the field that embeds it, so S should not move:\n%s", rs)
	}
}

func TestRenamedLocalTypeNamesBelongToTheirPackage(t *testing.T) {
	mainPkg := types.NewPackage("example.com/main", "main")
	libPkg := types.NewPackage("example.com/lib", "lib")
	setMonoTypeGoName(mainPkg, "Item_1", "Item")
	lib := types.NewTypeName(token.NoPos, libPkg, "Item_1", nil)
	types.NewNamed(lib, types.Typ[types.Int], nil)
	libPkg.Scope().Insert(lib)
	if name, ok := monoTypeGoName(lib); ok {
		t.Fatalf("lib.Item_1 should keep its own name, got %q", name)
	}
	local := types.NewTypeName(token.NoPos, mainPkg, "Item_1", nil)
	types.NewNamed(local, types.Typ[types.String], nil)
	mainPkg.Scope().Insert(local)
	if name, ok := monoTypeGoName(local); !ok || name != "Item" {
		t.Fatalf("main.Item_1 should print as Item, got %q, %v", name, ok)
	}
}
