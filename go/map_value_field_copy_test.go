package main

import (
	"strings"
	"testing"
)

// A map entry assigned from a struct field gets a cell of its own holding a
// copy of the field's value, not the field's cell (#409).
func TestMapValueFromFieldIsCopied(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Inner struct{ n int }

type K struct {
	x  int
	in Inner
}

func main() {
	s := K{x: 1}
	m := map[string]int{}
	m["a"] = s.x
	inners := map[string]Inner{}
	inners["i"] = s.in
	s.x = 2
	s.in.n = 3
	fmt.Println(m, inners)
}
`)
	for _, want := range []string{
		"let __map_value = Rc::new(RefCell::new(Some((*(*s.borrow().as_ref().unwrap()).x.borrow().as_ref().unwrap()).clone())));",
		"(*(*s.borrow().as_ref().unwrap()).r#in.borrow().as_ref().unwrap()).__go_value_clone()",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
	if strings.Contains(rust, "let __map_value = (*s.borrow().as_ref().unwrap()).x.clone();") {
		t.Fatalf("the map entry should not share the field's cell:\n%s", rust)
	}
}
