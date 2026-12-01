package main

import (
	"strings"
	"testing"
)

// TestNilPointerMapKeyIsOneKey checks that m[nil] builds its key from a
// cell that holds nothing, and that the key type takes every such cell,
// a nil pointer variable's too, for the one nil key (#441).
func TestNilPointerMapKeyIsOneKey(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func main() {
	m := map[*int]int{}
	m[nil] = 3
	fmt.Println(m[nil])
	delete(m, nil)
}
`)
	if strings.Contains(rust, "GoLocalPtrKey::new(None") {
		t.Fatalf("m[nil] should not pass None as the key's cell:\n%s", rust)
	}
	if strings.Count(rust, "GoLocalPtrKey::new(Rc::new(RefCell::new(None)))") < 3 {
		t.Fatalf("m[nil], its read and delete(m, nil) should all use a nil cell:\n%s", rust)
	}
	if !strings.Contains(rust, "fn addr(&self) -> usize { if self.1 { 0 } else {") {
		t.Fatalf("a nil key should have the one nil address:\n%s", rust)
	}
}

// TestPointerKeyOfNilValueVariableAndFieldCell checks that &a, the address
// of a nil slice variable, keys by its cell's identity instead of as a nil
// pointer (#446), and that a key reached through a field is made from a
// cell taken in a let of its own, so the field's guard is released before
// new looks into the cell, which can be the same one (n.next == n).
func TestPointerKeyOfNilValueVariableAndFieldCell(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type node struct{ next *node }

func main() {
	var a []int
	sk := map[*[]int]int{}
	sk[&a] = 1
	n := &node{}
	n.next = n
	nk := map[*node]int{}
	nk[n.next] = 1
	fmt.Println(sk[&a], nk[n])
}
`)
	if !strings.Contains(rust, "GoLocalPtrKey::of_cell(") {
		t.Fatalf("&a should key by its cell with of_cell:\n%s", rust)
	}
	if !strings.Contains(rust, "{ let __key_cell = ") {
		t.Fatalf("n.next's key should take its cell in a let of its own:\n%s", rust)
	}
	if !strings.Contains(rust, "pub fn of_cell(") {
		t.Fatalf("the key type should have of_cell:\n%s", rust)
	}
}
