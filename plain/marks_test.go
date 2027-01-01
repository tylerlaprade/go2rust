package plain

import (
	"maps"
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
	"unicode"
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

func helperNames(t *testing.T) []string {
	t.Helper()
	sources, err := filepath.Glob("*.go")
	if err != nil {
		t.Fatal(err)
	}
	item := regexp.MustCompile("(?m)^`?pub\\(super\\) (?:fn|struct|type) (\\w+)")
	var names []string
	for _, source := range sources {
		if strings.HasSuffix(source, "_test.go") {
			continue
		}
		text, err := os.ReadFile(source)
		if err != nil {
			t.Fatal(err)
		}
		for _, found := range item.FindAllStringSubmatch(string(text), -1) {
			names = append(names, found[1])
		}
	}
	if len(names) < 25 {
		t.Fatalf("found only %q", names)
	}
	return names
}

func TestAPackageMayHaveAHelpersName(t *testing.T) {
	for _, name := range helperNames(t) {
		if unicode.IsUpper(firstLetter(name)) {
			continue
		}
		f := File{helperModule: "helpers", helperItems: []string{name}, taken: map[string]bool{name: true}}
		list, _ := parse("mod " + name + "; fn main() { " + name + "::show(&" + name + "(1)); " + name + "::<u8>(2) }")
		f.writePaths(list)
		var got strings.Builder
		write(&got, list)
		want := "mod " + name + "; fn main() { " + name + "::show(&helpers::" + name + "(1)); helpers::" + name + "::<u8>(2) }"
		if got.String() != want {
			t.Errorf("wrote %s, want %s", &got, want)
		}
		only, _ := parse("fn main() { " + name + "::show(1) }")
		if names(only, name) {
			t.Errorf("a package named %s counts as a use of the helper", name)
		}
	}
}

func TestALocalMayHaveAHelpersNameInEveryFile(t *testing.T) {
	p := checked(t, "package main\nfunc main() {}")
	for _, name := range helperNames(t) {
		if unicode.IsUpper(firstLetter(name)) {
			continue
		}
		taken := map[string]bool{name: true}
		files := []File{
			{Main: true, Package: p, taken: taken, Rust: "fn first() {}"},
			{Package: p, taken: taken, Rust: "fn main() { let " + name + nameMark + " = " + name + "(1); }"},
		}
		e := &writer{judge: &judge{Package: p}, helpers: map[string]string{name: "pub(super) fn " + name + "(n: isize) {}"}}
		e.modules(&files[0], []string{"main"}, map[string]string{})
		finish(files)
		if want := "let " + name + " = helpers::" + name + "(1);"; !strings.Contains(files[1].Rust, want) {
			t.Errorf("no %s in %s", want, files[1].Rust)
		}
	}
}

func TestATypeOfTheHelpersKeepsItsPath(t *testing.T) {
	f := File{helperModule: "helpers", helperItems: []string{"LineReader"}, taken: map[string]bool{"LineReader": true}}
	list, _ := parse("LineReader::default()")
	f.writePaths(list)
	var got strings.Builder
	if write(&got, list); got.String() != "helpers::LineReader::default()" {
		t.Errorf("wrote %s", &got)
	}
}
