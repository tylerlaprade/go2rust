package main

import (
	"strings"
	"testing"
)

// A value of one of the program's interfaces put into an interface{} holds
// the interface's dynamic value, a pointer as its handle, and asserting an
// interface{} to the interface matches a pointer's handle (#523,
// interface_value_into_any).
func TestInterfaceValueIntoAnyHoldsItsDynamicValue(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type I interface{ M() string }

type v struct{ n int }

func (x v) M() string { return "v" }

type p struct{ n int }

func (x *p) M() string { return "p" }

func main() {
	var i I = v{1}
	var a any = i
	_, ok := a.(v)
	j, ok2 := a.(I)
	fmt.Println(ok, ok2, j.M())
}
`)
	for _, want := range []string{
		"match __iface_opt { None => ",
		"let __iface_any = (**__iface).__go_as_any(); ",
		"if let Some(typed_val) = __iface_any.downcast_ref::<pPtr>() { Box::new(typed_val.0.clone()) as Box<dyn Any> } else ",
		"if let Some(typed_val) = __iface_any.downcast_ref::<v>() { Box::new(typed_val.clone()) as Box<dyn Any> } else ",
		"if let Some(typed_val) = any_val.downcast_ref::<Rc<RefCell<Option<p>>>>() {",
		"Box::new(pPtr(typed_val.clone())) as Box<dyn I>",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
}

// With Rust generics, an unused generic type that implements the interface
// is a declaration, not a type to downcast to.
func TestInterfaceValueIntoAnySkipsGenericDeclarations(t *testing.T) {
	t.Setenv("GO2RUST_GENERIC_RUST", "1")
	rust := transpileTypedRegression(t, `package main

import "fmt"

type I interface{ M() string }

type v struct{ n int }

func (x v) M() string { return "v" }

type Spare[T any] struct{ v T }

func (s Spare[T]) M() string { return "spare" }

func main() {
	var i I = v{1}
	var a any = i
	_, ok := a.(v)
	fmt.Println(ok)
}
`)
	start := strings.Index(rust, "let __iface_any = ")
	if start < 0 {
		t.Fatalf("i is not boxed as its dynamic value:\n%s", rust)
	}
	box := rust[start:]
	box = box[:strings.Index(box, "\n")]
	if !strings.Contains(box, "__iface_any.downcast_ref::<v>()") {
		t.Fatalf("v is a candidate:\n%s", box)
	}
	if strings.Contains(box, "Spare") {
		t.Fatalf("the generic declaration is downcast to:\n%s", box)
	}
}
