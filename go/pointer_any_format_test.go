package main

import (
	"strings"
	"testing"
)

// A pointer to a number, a string, a bool or a type defined as one prints
// as its address when it is held in an interface, and a pointer to a named
// collection as & and the collection, as fmt prints them (#520,
// pointers_to_scalars_in_interfaces).
func TestPointersToScalarsInInterfacesHaveFormatArms(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type level int

type names []string

func main() {
	x := 3
	n := level(2)
	ns := names{"a"}
	fmt.Println([]any{&x, &n, &ns})
}
`)
	for _, want := range []string{
		`downcast_ref::<Rc<RefCell<Option<i64>>>>()`,
		`downcast_ref::<Rc<RefCell<Option<level>>>>()`,
		`format!("{:p}", Rc::as_ptr(v))`,
		`format!("&{}", __pointee)`,
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
}

// A pointer to a scalar printed through its text method holds no lock of
// the pointee's cell while the method runs (pointers_to_scalars_in_interfaces).
// A value-receiver method runs on a copy of the value. A pointer-receiver
// method runs on a copy that shares the pointee's storage, so its write
// reaches the variable, and one with no name for its receiver runs for a
// nil pointer too. A method that compares its receiver with nil is called
// through its nil-receiver helper with the pointer.
func TestScalarPointerTextMethodsRunWithTheCellUnlocked(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type gauge int

func (g gauge) String() string { return fmt.Sprint(int(g)) }

type counter int

func (c *counter) String() string { *c++; return "seen" }

type mark int

func (*mark) String() string { return "mark" }

type label int

func (l *label) String() string {
	if l == nil {
		return "missing"
	}
	return "label"
}

type items []gauge

func main() {
	g, k, m, l := gauge(4), counter(1), mark(2), label(3)
	its := items{1}
	fmt.Println(any(&g), any(&k), any(&m), any(&l), any(&its))
}
`)
	for _, want := range []string{
		`{ let __pointee = (*v.borrow()).clone(); match __pointee { Some(mut __receiver) => (*__receiver.string().borrow().as_ref().unwrap()).clone(), None => "<nil>".to_string() } }`,
		`let mut __shared = __n.clone(); __shared.0 = __n.0.clone(); __shared }); match __pointee { Some(mut __receiver) => (*__receiver.string().borrow().as_ref().unwrap()).clone(), None => "<nil>".to_string() } }`,
		`let mut __receiver = __pointee.unwrap_or_default(); (*__receiver.string().borrow().as_ref().unwrap()).clone() }`,
		`(*__go_nil_recv_label__string(v.clone()).borrow().as_ref().unwrap()).clone()`,
		`|| match { let __pointee = (*v.borrow()).clone(); __pointee } { Some(__pointee) => format!("&{}", __pointee), None => "<nil>".to_string() })`,
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
}

// fmt prints a pointer through Error() string or String() string only:
// rank's Error returns an int, so it prints through String, and tagged's
// String returns a Label, so it prints as its address.
func TestScalarPointerTextMethodsNeedFmtsSignatures(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type rank int

func (r *rank) Error() int { return 7 }

func (r *rank) String() string { return "rank" }

type Label string

type tagged int

func (t *tagged) String() Label { return "label" }

func main() {
	rk, tg := rank(1), tagged(2)
	fmt.Println(any(&rk), any(&tg))
}
`)
	for _, want := range []string{
		"downcast_ref::<Rc<RefCell<Option<rank>>>>() {\n        { let __pointee = (*v.borrow()).as_ref().map(|__n| { let mut __shared = __n.clone(); __shared.0 = __n.0.clone(); __shared }); match __pointee { Some(mut __receiver) => (*__receiver.string()",
		"downcast_ref::<Rc<RefCell<Option<tagged>>>>() {\n        if v.try_borrow()",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
}
