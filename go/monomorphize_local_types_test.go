package main

import (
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
