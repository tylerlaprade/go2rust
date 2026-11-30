package main

import (
	"strings"
	"testing"
)

// TestPlusVReachesStructsInInterfaces checks that %+v of an interface value
// sets the flag format_any reads, that format_any's struct cases print the
// field names under it, and that a struct's interface field passes %+v on
// (#330).
func TestPlusVReachesStructsInInterfaces(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Point struct{ X, Y int }

type R struct{ V any }

func main() {
	var x any = Point{1, 2}
	fmt.Printf("%+v %+v\n", x, R{x})
}
`)
	for _, want := range []string{
		"go_format_plus(true, || ",
		`if go_format_plus_active() { format!("{:#}", v) } else { format!("{}", v) }`,
		"go_format_plus(__go_plus, || format!(",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
}

// TestPlusVFlagIsScopedToEachPrint checks that every print of a value an
// interface holds sets the flag for its own verb, so a %v inside a String
// method that a %+v calls prints no field names, and that the decision comes
// from the argument's type, not from the text it lowers to.
func TestPlusVFlagIsScopedToEachPrint(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Point struct{ X, Y int }

type Label struct{ inner any }

func (l Label) String() string { return fmt.Sprintf("%v", l.inner) }

type Line struct{ inner any }

func (l Line) String() string { return fmt.Sprint(l.inner) }

func main() {
	var v any = Label{inner: Point{1, 2}}
	fmt.Printf("%+v %T\n", v, v)
	fmt.Println(Line{inner: v})
	fmt.Printf("%+v\n", "format_any")
}
`)
	if got := strings.Count(rust, "go_format_plus(false, || "); got < 2 {
		t.Fatalf("want the %%v in String and the Sprint in String to scope the flag, got %d:\n%s", got, rust)
	}
	if strings.Contains(rust, `go_format_plus(true, || "format_any"`) {
		t.Fatalf("a string operand must not set the flag:\n%s", rust)
	}
	if got := strings.Count(rust, "go_format_plus(true, || "); got != 1 {
		t.Fatalf("want one %%+v scope, for v and not for its %%T, got %d:\n%s", got, rust)
	}
}

// TestPlusVShadowedNilIsAValue checks that R{nil} with nil a variable keeps
// the variable's value in the interface field: go/types says which nil it is.
func TestPlusVShadowedNilIsAValue(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type R struct{ V any }

func main() {
	nil := 42
	r := R{nil}
	fmt.Printf("%+v\n", r)
}
`)
	if strings.Contains(rust, "v: Rc::new(RefCell::new(None))") {
		t.Fatalf("the shadowing variable is a value, not the nil interface:\n%s", rust)
	}
	// The field boxes the variable's value, a copy of what the binding,
	// renamed from nil (#457), holds.
	if !strings.Contains(rust, "R { v: Rc::new(RefCell::new(Some(Box::new({ let __arg_holder = "+shadowedNilName+".clone();") {
		t.Fatalf("the field should box the shadowing variable:\n%s", rust)
	}
}

// TestFormatPlusFlagHelperTracking checks that the flag is imported wherever
// it is defined or shared, that a shared stub crate defines it once for every
// crate, and that the definition restores the flag on unwinding too.
func TestFormatPlusFlagHelperTracking(t *testing.T) {
	ht := &HelperTracker{needsFormatPlusFlag: true}
	for _, names := range [][]string{ht.ImportNames(), ht.ImportNamesOmittingSharedStdlibHelpers()} {
		joined := strings.Join(names, ",")
		if !strings.Contains(joined, "go_format_plus") || !strings.Contains(joined, "go_format_plus_active") {
			t.Fatalf("missing flag imports in %v", names)
		}
	}
	if ht.withoutSharedStdlibHelpers().needsFormatPlusFlag {
		t.Fatalf("a crate with a shared stub crate must not define its own flag")
	}
	if !ht.sharedStdlibHelpersOnly().needsFormatPlusFlag {
		t.Fatalf("the shared stub crate must define the flag")
	}
	var out strings.Builder
	generateFormatPlusFlag(&out)
	if !strings.Contains(out.String(), "impl Drop for GoFormatPlusRestore") {
		t.Fatalf("the flag must be restored by a guard:\n%s", out.String())
	}
	arm := anyFormatArm{expr: `format!("{}", v)`, fields: true}
	if got := anyFormatArmExprUnderPlusFlag(arm); !strings.Contains(got, `go_format_plus_active()`) {
		t.Fatalf("a struct arm must read the flag, got %q", got)
	}
	if got := anyFormatArmExprUnderPlusFlag(anyFormatArm{expr: "v.to_string()", text: true}); got != "v.to_string()" {
		t.Fatalf("a text arm prints as before, got %q", got)
	}
}

// TestPlusVDoesNotReachSprintOperands checks that fmt.Sprint nested in a %+v
// argument prints its operand as %v does: its operands are lowered outside
// the enclosing verb.
func TestPlusVDoesNotReachSprintOperands(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Point struct{ X int }

func main() {
	var x any = Point{1}
	fmt.Printf("%+v\n", fmt.Sprint(x))
}
`)
	if strings.Contains(rust, "go_format_plus(true, || ") {
		t.Fatalf("Sprint's operand must not take the enclosing %%+v:\n%s", rust)
	}
	if !strings.Contains(rust, "go_format_plus(false, || ") {
		t.Fatalf("Sprint's operand should print with the flag off:\n%s", rust)
	}
}

// TestPlusVFieldNamesFollowTheProgram checks that a package with no %+v of
// its own gives its structs the field-name form when another package of the
// program formats with %+v, which can print them.
func TestPlusVFieldNamesFollowTheProgram(t *testing.T) {
	prev := currentContext
	defer func() { currentContext = prev }()
	currentContext = &TranspileContext{Session: &TranspileSession{ProgramFormatsWithPlusV: true}}
	if !packageFormatsWithPlusV() {
		t.Fatalf("a %%+v anywhere in the program should reach every package")
	}
	currentContext = &TranspileContext{Session: &TranspileSession{}}
	if packageFormatsWithPlusV() {
		t.Fatalf("without type info or a %%+v in the program, nothing formats with %%+v")
	}
}

// TestPlusVScopesStructMapFields checks that a struct's map field is printed
// in the struct's own flag scope, so a %v of the struct inside a %+v prints
// what its map holds without field names.
func TestPlusVScopesStructMapFields(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Point struct{ X int }

type Inner struct{ M map[string]any }

func main() {
	fmt.Printf("%+v\n", Inner{map[string]any{"p": Point{1}}})
}
`)
	display := rust[strings.Index(rust, "impl std::fmt::Display for Inner"):]
	display = display[:strings.Index(display, "\n}\n")]
	if !strings.Contains(display, "go_format_plus(__go_plus, || ") {
		t.Fatalf("the map field should print in the struct's flag scope:\n%s", display)
	}
}
