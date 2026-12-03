package main

import (
	"strings"
	"testing"
)

// fmt calls no String or Error method on a value it reached through an
// unexported field, at any depth (#388): the struct's Display prints such a
// field with go_format_hidden's flag set, and the Display of each type with
// a method that a field like that reaches prints its plain value then.
func TestUnexportedFieldsPrintWithoutMethods(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type level int

func (l level) String() string { return "L" }

type inner struct{ v level }

func (i inner) String() string { return "I" }

type outer struct {
	in  inner
	Out inner
	m   map[string]level
}

func main() {
	fmt.Println(outer{inner{3}, inner{4}, map[string]level{"a": 1}})
}
`)
	for _, want := range []string{
		// inner prints its fields while the flag is set, and calls String
		// otherwise.
		"impl std::fmt::Display for inner {\n    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {\n        if !go_format_hidden_active() {\n            return {\n                write!(f, \"{}\", (*self.string()",
		// level, reached through inner's field, prints its number.
		"impl Display for level {\n    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {\n        if go_format_hidden_active() {\n            return write!(f, \"{}\", self.0.borrow().as_ref().unwrap());\n        }",
		// outer's unexported fields print with the flag set; Out doesn't.
		"let __go_fmt_0 = go_format_hidden(|| format!(\"{}\", (*self.r#in.borrow().as_ref().unwrap())));",
		"let __go_fmt_1 = format!(\"{}\", (*self.out.borrow().as_ref().unwrap()));",
		"let __go_fmt_2 = go_format_hidden(|| format!(\"{}\", format_map(&self.m)));",
		"fn go_format_hidden<R>(__print: impl FnOnce() -> R) -> R {",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
}

// A program whose unexported fields reach no type with a String or Error
// method prints as it did.
func TestUnexportedFieldsWithoutMethodsPrintAsBefore(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type level int

func (l level) String() string { return "L" }

type point struct{ x, y int }

type holder struct {
	p point
	L level
}

func main() {
	fmt.Println(holder{point{1, 2}, 3})
}
`)
	if strings.Contains(rust, "go_format_hidden") {
		t.Fatalf("nothing should print hidden:\n%s", rust)
	}
}
