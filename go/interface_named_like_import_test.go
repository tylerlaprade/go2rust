package main

import (
	"strings"
	"testing"
)

func TestInterfaceNamedLikeRustImportTakesAnotherName(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Display interface{ Show() string }

type Formatter interface {
	Display
	Format(n int) string
}

type item struct{ n int }

func (i item) Show() string        { return fmt.Sprint(i.n) }
func (i item) Format(n int) string { return fmt.Sprint(i.n * n) }

func main() {
	var f Formatter = item{4}
	var d Display = f
	fmt.Println(f.Format(2), d.Show())
}
`)
	for _, want := range []string{
		"pub trait Display_: std::fmt::Display + Any {",
		"pub trait Formatter_: Display_ + std::fmt::Display + Any {",
		"fn __go_clone_box_display(&self) -> Box<dyn Display_>;",
		"impl Display_ for item {",
		"impl Formatter_ for item {",
		"impl Display_ for Box<dyn Formatter_> {",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
	if strings.Contains(rust, "pub trait Display:") || strings.Contains(rust, "impl Display for item") {
		t.Fatalf("the interface's trait must not take std's Display name:\n%s", rust)
	}
}

func TestNamedEmptyInterfaceIsBoxedAny(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Any interface{}

type Holder struct{ v Any }

func main() {
	var a Any = 7
	h := Holder{v: a}
	fmt.Println(a, h.v)
}
`)
	if strings.Contains(rust, "pub trait Any") || strings.Contains(rust, "impl Any_ for") {
		t.Fatalf("an empty interface has no trait:\n%s", rust)
	}
	if !strings.Contains(rust, "let mut a: Rc<RefCell<Option<Box<dyn Any>>>> =") {
		t.Fatalf("a variable of an empty interface holds a boxed Any:\n%s", rust)
	}
}

// TestInterfaceNamedWithTrailingUnderscoreKeepsItsSuffix checks that only
// a trait that took another name gets its Go name's suffix back: Debug_ and
// Debug__ that the package declares keep suffixes of their own, so a trait
// and its supertrait never share a helper method's name.
func TestInterfaceNamedWithTrailingUnderscoreKeepsItsSuffix(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

type Debug_ interface{ A() string }

type Debug__ interface {
	Debug_
	B() string
}

type Display interface{ Show() string }

type Display_ interface{ Show2() string }

type v struct{}

func (v) A() string     { return "a" }
func (v) B() string     { return "b" }
func (v) Show() string  { return "show" }
func (v) Show2() string { return "show2" }

func main() {
	var d Debug__ = v{}
	var s Display = v{}
	var s2 Display_ = v{}
	_, _, _ = d, s, s2
}
`)
	for _, want := range []string{
		"fn __go_eq_debug_(&self, other: &dyn Debug_) -> bool;",
		"fn __go_eq_debug__(&self, other: &dyn Debug__) -> bool;",
		"pub trait Display__: std::fmt::Display + Any {\n    fn __go_clone_box_display(&self)",
		"pub trait Display_: std::fmt::Display + Any {\n    fn __go_clone_box_display_(&self)",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
}

// TestRenamedInterfaceKeepsItsAdaptersAndShadows checks that an interface
// whose trait took another name still gets the adapters and impls its Go
// name is registered under, and that a reassigned parameter's shadow names
// its renamed trait.
func TestRenamedInterfaceKeepsItsAdaptersAndShadows(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Display interface {
	Show() string
	Extra()
}

type Viewer interface{ Show() string }

type item struct{}

func (item) Show() string { return "item" }
func (item) Extra()       {}

func view(v Viewer) string { return v.Show() }

func reset(d Display) Display {
	d = nil
	return d
}

func main() {
	var d Display = item{}
	fmt.Println(view(d), reset(d) == nil)
}
`)
	for _, want := range []string{
		"pub struct Display_AsViewer(pub Box<dyn Display_>);",
		"impl Viewer for Display_AsViewer {",
		"Display_::__go_clone_box_display(__v.as_ref())",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
	if strings.Contains(rust, " Display::__go_clone_box_display(") {
		t.Fatalf("the shadow must not name std's Display:\n%s", rust)
	}
}
