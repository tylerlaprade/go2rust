package main

import (
	"strings"
	"testing"
)

// a, b := []int{1}, [2]int{}: a literal of an unnamed slice, array or map
// type is already its variable's handle, as a := []int{1} gives, so the
// parallel declaration doesn't put it in another cell.
func TestParallelShortDeclarationDoesNotRewrapCollectionLiterals(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type P struct{ X int }

func main() {
	a, b := [2]int{1, 2}, []int{3}
	c, d := P{1}, map[string]int{"a": 1}
	fmt.Println(a, b, c, d)
}
`)
	for _, want := range []string{
		"let (mut a, mut b) = (Rc::new(RefCell::new(Some([1i64, 2i64]))), Rc::new(RefCell::new(Some(vec![3i64]))));",
		"let (mut c, mut d) = (Rc::new(RefCell::new(Some(P {",
		"Rc::new(RefCell::new(Some(BTreeMap::<String, Rc<RefCell<Option<i64>>>>::from([",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
	if strings.Contains(rust, "Some(Rc::new(RefCell::new(Some(") {
		t.Fatalf("a literal should not be wrapped twice:\n%s", rust)
	}
}

// An array literal of zero struct values only, [2]P{}, names the element
// type: nothing else in it tells Rust what the elements are.
func TestZeroStructArrayLiteralNamesItsElementType(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type P struct{ X int }

func main() {
	e := [2]P{}
	fmt.Println(e, [2]P{{1}})
}
`)
	if !strings.Contains(rust, "[<P as Default>::default(), <P as Default>::default()]") {
		t.Fatalf("the zero elements should name P:\n%s", rust)
	}
	if !strings.Contains(rust, "[P { x: Rc::new(RefCell::new(Some(1))), ..Default::default() }, Default::default()]") {
		t.Fatalf("a literal with an element of its own keeps Default::default():\n%s", rust)
	}
}
