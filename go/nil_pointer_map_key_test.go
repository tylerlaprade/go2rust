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
