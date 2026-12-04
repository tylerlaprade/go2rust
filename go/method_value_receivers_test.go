package main

import (
	"strings"
	"testing"
)

// p.M, a method with a value receiver taken through a pointer, copies *p
// when the method value is made, and a defer or go statement copies the
// receiver of its call at the statement: later writes through the
// pointer, or to the element or the embedded field, aren't seen.
func TestValueReceiverIsCopiedWhenTheMethodValueIsMade(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Item struct{ Title string }

func (i Item) Label() string { return i.Title }

type Book struct {
	Item
	Pages int
}

func (b Book) Print() { fmt.Println(b.Label(), b.Pages) }

func main() {
	b := &Book{Item{"Dune"}, 412}
	label := b.Label
	print := b.Print
	books := []Book{{Item{"SPQR"}, 608}}
	defer books[0].Print()
	defer b.Print()
	b.Title = "Renamed"
	books[0].Pages = 1
	fmt.Println(label())
	print()
}
`)
	for _, want := range []string{
		// b.Label is b.Item.Label: the embedded Item, copied.
		"let mut label = Rc::new(RefCell::new(Some({ let mut __recv = { let __selector_holder = (*b.borrow().as_ref().unwrap()).item.clone();",
		// b.Print is (*b).Print: Go's copy of the pointee.
		"let mut print = Rc::new(RefCell::new(Some({ let mut __recv = { let __v = (*b.borrow().as_ref().unwrap()).__go_value_clone(); __v };",
		"let mut __go_call_arg_1 = Rc::new(RefCell::new(Some((*books.borrow().as_ref().unwrap())[(0) as usize].clone().__go_value_clone())));",
		"let mut __go_call_arg_2 = Rc::new(RefCell::new(Some({ let __v = (*b.borrow().as_ref().unwrap()).__go_value_clone(); __v })));",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
}

// A method value passed to a deferred call is evaluated at the statement,
// as any other argument is.
func TestDeferredMethodValueArgumentIsHoisted(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Book struct{ Pages int }

func (b Book) Summary() string { return fmt.Sprint(b.Pages) }

func show(f func() string) { fmt.Println(f()) }

func main() {
	b := &Book{412}
	defer show(b.Summary)
	b.Pages = 1
}
`)
	if !strings.Contains(rust, "let mut __go_call_arg_1 = ") || !strings.Contains(rust, "show(Rc::new(RefCell::new({ let __func_value = (*__go_call_arg_1_defer_captured.borrow()).clone();") {
		t.Fatalf("b.Summary should be hoisted before the defer:\n%s", rust)
	}
}

// A deferred call on an interface held in a field, or on a pointer read
// with an index, evaluates that receiver at the defer statement.
func TestDeferredInterfaceAndPointerReceiversAreHoisted(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Closer interface{ Close() }

type file struct{ name string }

func (f file) Close() { fmt.Println("close", f.name) }

type pfile struct{ name string }

func (f *pfile) Close() { fmt.Println("pclose", f.name) }

type holder struct{ c Closer }

func main() {
	h := &holder{c: file{"a"}}
	defer h.c.Close()
	i := 0
	arr := []*pfile{{"i0"}, {"i1"}}
	defer arr[i].Close()
	i = 1
	h.c = file{"z"}
}
`)
	for _, want := range []string{
		"let mut __go_call_arg_1 = { let __iface_value = (*h.borrow().as_ref().unwrap()).c.borrow().clone(); Rc::new(RefCell::new(__iface_value)) };",
		"let __result = __recv.close();",
		"let mut __go_call_arg_2 = (*arr.borrow().as_ref().unwrap())[((*i.borrow().as_ref().unwrap())) as usize].clone().clone();",
		"let __go_call_arg_2_defer_captured = __go_call_arg_2.clone();",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
}
