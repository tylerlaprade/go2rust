package main

import (
	"strings"
	"testing"
)

// A value of a defined slice type of structs prints through the newtype's
// Display, made again around the slice's handle; an element of a slice of
// that type is the newtype; and sort.Slice sorts the slice the newtype
// holds (#583).
func TestDefinedSliceOfStructsPrintsNestsAndSorts(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import (
	"fmt"
	"sort"
)

type Person struct{ Age int }
type People []Person
type Teams []People

func main() {
	people := People{{30}, {25}}
	sort.Slice(people, func(i, j int) bool { return people[i].Age < people[j].Age })
	teams := Teams{people, {{41}}, nil}
	fmt.Println(people, teams)
}
`)
	for _, want := range []string{
		"impl Display for Teams",
		"format!(\"{}\", People({ let __named_slice = people.borrow()",
		"format!(\"{}\", Teams({ let __named_slice = teams.borrow()",
		"let __sort_target = { let __named_slice = people_closure_clone.borrow().as_ref().map(|__v| __v.0.clone())",
		"People::default()",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("expected %q in:\n%s", want, rust)
		}
	}
	if strings.Contains(rust, "format_slice(&people)") || strings.Contains(rust, "format_slice(&teams)") {
		t.Fatalf("format_slice takes a slice's cell, which a newtype holds rather than is:\n%s", rust)
	}
}
