package plain

import (
	"maps"
	"strings"
	"testing"
)

func TestAProgramsNameNeverStandsForRustsOwn(t *testing.T) {
	const program = `type Vec struct{ N int }; type Clone struct{ N int }; type T struct{ S string }; func (t T) Clone() T { return T{t.S + "'"} }
func main() { list := []string{"a"}; list = append(list, "b"); a := T{"a"}; b := a; clone := 1; fmt.Println(list[1], a.S, b.S, b.Clone().S, Vec{1}.N, Clone{2}.N, clone) }`
	rust := translated(t, program)
	for _, want := range []string{": std::vec::Vec<String>", "let b = std::clone::Clone::clone(&a)", "Vec { n: 1", "Clone { n: 2"} {
		if !strings.Contains(strings.Join(strings.Fields(rust), " "), want) {
			t.Errorf("no %s in\n%s", want, rust)
		}
	}
	if strings.Contains(rust, nameMark) {
		t.Errorf("a mark is left in\n%s", rust)
	}
	paths := libraryPaths
	defer func() { libraryPaths = paths }()
	libraryPaths = maps.Clone(paths)
	delete(libraryPaths, "Vec")
	if out := Emit(checked(t, "package main\nimport \"fmt\"\n"+program)); len(out.Refusals) != 1 || !strings.Contains(out.Refusals[0].Reason, "its own name Vec") {
		t.Errorf("without a path for Vec: %v", out.Refusals)
	}
}

func TestAnImportLeavesOutWhatTheProgramNames(t *testing.T) {
	f := File{taken: map[string]bool{"HashMap": true, "Write": true, "Cell": true}}
	for from, to := range map[string]string{
		"use std::collections::HashMap;":            "",
		"use std::collections::HashSet;":            "use std::collections::HashSet;",
		"use std::collections::{HashMap, HashSet};": "use std::collections::{HashSet};",
		"use std::io::{self, Write};":               "use std::io::{self, Write as _};",
		"use std::{cell::Cell, rc::Rc};":            "use std::{rc::Rc};",
	} {
		if got := f.importOf(from); got != to {
			t.Errorf("%s became %s", from, got)
		}
	}
}
