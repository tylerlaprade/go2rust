package main

import (
	"strings"
	"testing"
)

// Values of an interface and of one it is assignable to compare as values
// of the wider one: through its supertrait when the narrower embeds it, and
// through the box's adapter when it only has its methods (#511,
// interface_compare_with_embedded_interface).
func TestValuesOfAssignableInterfacesCompare(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Inner interface{ A() string }

type Outer interface {
	Inner
	B() string
}

type Deep interface {
	Outer
	C() string
}

type Wide interface {
	A() string
	W() string
}

type v struct{}

func (v) A() string { return "a" }
func (v) B() string { return "b" }
func (v) C() string { return "c" }
func (v) W() string { return "w" }

func main() {
	var d Outer = v{}
	var e Inner = d
	var w Wide = v{}
	var deep Deep = v{}
	fmt.Println(d == e, e == w, deep != e)
}
`)
	for _, want := range []string{
		"__narrow.__go_eq_inner(__wide)",
		"__wide.__go_eq_inner(__narrow as &dyn Inner)",
		"impl Inner for Box<dyn Deep> {",
		"impl Outer for Box<dyn Deep> {",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
	outerAdapter := rust[strings.Index(rust, "impl Outer for Box<dyn Deep> {"):]
	outerAdapter = outerAdapter[:strings.Index(outerAdapter, "\n}")]
	if strings.Contains(outerAdapter, "fn a(") {
		t.Fatalf("Outer's adapter writes only Outer's own methods; A is Inner's:\n%s", outerAdapter)
	}
}

// The operands are read in source order even when the wider interface is
// on the left, where the narrower one is the receiver of the equality.
func TestAssignableInterfaceOperandsAreReadInSourceOrder(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Inner interface{ A() string }

type Outer interface {
	Inner
	B() string
}

type v struct{}

func (v) A() string { return "a" }
func (v) B() string { return "b" }

func inner() Inner { return v{} }
func outer() Outer { return v{} }

func main() {
	fmt.Println(inner() == outer())
}
`)
	wide, narrow := strings.Index(rust, "let __wide_holder = inner()"), strings.Index(rust, "let __narrow_holder = outer()")
	if wide < 0 || narrow < 0 || wide > narrow {
		t.Fatalf("inner() is read before outer():\n%s", rust)
	}
	// Neither cell is borrowed until both operands are evaluated, so a call
	// can assign the other operand's variable.
	if guard := strings.Index(rust, "let __narrow_guard"); guard < narrow || strings.Index(rust, "let __wide_guard") < narrow {
		t.Fatalf("the operands' cells are borrowed after both are evaluated:\n%s", rust)
	}
}

// A call in the right operand runs before an operand on the left that has
// no call reads its storage, as gc orders them: m[0] == drop0() reads m[0]
// after drop0 deletes it.
func TestAssignableInterfaceRightCallRunsBeforeAPlainLeftOperand(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Inner interface{ A() string }

type Outer interface {
	Inner
	B() string
}

type v struct{}

func (v) A() string { return "a" }
func (v) B() string { return "b" }

func main() {
	m := map[int]Inner{0: v{}}
	drop0 := func() Outer { delete(m, 0); return v{} }
	fmt.Println(m[0] == drop0())
}
`)
	call, lookup := strings.Index(rust, "let __narrow_holder = "), strings.Index(rust, "let __wide_holder = { let __map_holder = m.clone()")
	if call < 0 || lookup < 0 || call > lookup {
		t.Fatalf("drop0() runs before m[0] is read:\n%s", rust)
	}
}

// An Inner holding a Wide, which has Inner's methods without embedding it,
// compares as the Wide it holds: with another Inner holding a Wide through
// Wide's equality, and with any other value through that value's equality
// (#531).
func TestStructurallyAdaptedInterfaceValuesCompare(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Inner interface{ A() string }

type Wide interface {
	A() string
	W() string
}

type v struct{}

func (v) A() string { return "a" }
func (v) W() string { return "w" }

func main() {
	var w Wide = v{}
	var i Inner = w
	var j Inner = v{}
	fmt.Println(i == j)
}
`)
	for _, want := range []string{
		"fn __go_adapted(&self) -> Option<&dyn Any> { None }",
		"fn __go_adapted(&self) -> Option<&dyn Any> {\n        Some(self)",
		"if let Some(__other) = other.__go_adapted().and_then(|__adapted| __adapted.downcast_ref::<Box<dyn Wide>>()) {\n            return (**self).__go_eq_wide(__other.as_ref());",
		"let __eq = other.__go_eq_inner(self);",
		"if Inner::__go_as_any(self).type_id() != other.__go_as_any().type_id() {\n            return false;",
		"__comparing.contains(&__pair) || __comparing.contains(&(__pair.1, __pair.0))",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
	if strings.Contains(rust, "interface equality for structurally adapted") {
		t.Fatalf("the adapter compares instead of panicking:\n%s", rust)
	}
}
