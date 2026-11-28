package main

import (
	"strings"
	"testing"
)

// true and false given to a defined bool type are its values: the newtype
// around the bool, once, in a struct field, an assignment, a conversion and
// a declaration alike (#386). A constant of the type keeps its name.
func TestDefinedBoolConstantsAreWrappedOnce(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type toggle bool

type s struct{ f toggle }

const on toggle = true

func main() {
	var w toggle = true
	u := toggle(false)
	w = false
	fmt.Println(s{true}, s{on}, toggle(on), w, u)
}
`)
	for _, want := range []string{
		"s { f: Rc::new(RefCell::new(Some(toggle(Rc::new(RefCell::new(Some(true))))))",
		"let mut w: Rc<RefCell<Option<toggle>>> = Rc::new(RefCell::new(Some(toggle(Rc::new(RefCell::new(Some(true)))))));",
		"let mut u = Rc::new(RefCell::new(Some(toggle(Rc::new(RefCell::new(Some(false)))))));",
		"s { f: Rc::new(RefCell::new(Some(toggle(Rc::new(RefCell::new(Some(ON))))))",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("expected %q:\n%s", want, rust)
		}
	}
	if strings.Contains(rust, "toggle(Rc::new(RefCell::new(Some(toggle(") {
		t.Fatalf("a bool constant should be wrapped in its newtype once:\n%s", rust)
	}
}
