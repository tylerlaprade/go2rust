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

// A pointer to a scalar whose String method is called through it gives the
// method a copy of the pointee, with the cell's lock released, so a method
// that reads the pointee again through another pointer does not wait on
// that lock (pointers_to_scalars_in_interfaces_goroutines).
func TestScalarPointerStringRunsOnACopyOfThePointee(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type gauge int

func (g gauge) String() string { return fmt.Sprint(int(g)) }

func main() {
	g := gauge(4)
	fmt.Println(any(&g))
}
`)
	want := `match { let __pointee = (*v.borrow()).clone(); __pointee } { Some(__pointee) => format!("{}", __pointee), None => "<nil>".to_string() }`
	if !strings.Contains(rust, want) {
		t.Fatalf("missing %q:\n%s", want, rust)
	}
}
