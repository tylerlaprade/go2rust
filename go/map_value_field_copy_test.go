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
		"let __map_value = Rc::new(RefCell::new((*s.borrow().as_ref().unwrap()).x.borrow().as_ref().map(|__go_field| __go_field.clone())));",
		"(*s.borrow().as_ref().unwrap()).r#in.borrow().as_ref().map(|__go_field| __go_field.__go_value_clone())",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
	if strings.Contains(rust, "let __map_value = (*s.borrow().as_ref().unwrap()).x.clone();") {
		t.Fatalf("the map entry should not share the field's cell:\n%s", rust)
	}
}

// A parenthesized field is copied as the field is, a field's empty cell
// stays empty, and a sync.Mutex field, a bare GoMutex, goes into the
// entry's cell as it is.
func TestMapValueFromFieldShapes(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import (
	"fmt"
	"sync"
)

type Inner struct{ n int }

type K struct {
	in Inner
	mu sync.Mutex
}

func main() {
	var s K
	inners := map[string]Inner{}
	inners["i"] = (s.in)
	locks := map[int]sync.Mutex{}
	locks[0] = s.mu
	fmt.Println(len(inners), len(locks))
}
`)
	for _, want := range []string{
		".r#in.borrow().as_ref().map(|__go_field| __go_field.__go_value_clone())",
		"let __map_value = Rc::new(RefCell::new(Some((*s.borrow().as_ref().unwrap()).mu.clone())));",
	} {
		if !strings.Contains(rust, want) {
			t.Errorf("missing %q:\n%s", want, rust)
		}
	}
}
