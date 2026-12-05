package main

import (
	"strings"
	"testing"
)

// []byte(b) of a []byte was written as the bytes of a string, b.as_bytes(),
// which a slice has not. It is b's slice in a cell of its own.
func TestByteSliceConversionOfByteSliceIsTheSlice(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func main() {
	b := []byte("ab")
	c := []byte(b)
	c[0] = 'Z'
	fmt.Println(string(b), string(c))
}
`)
	if strings.Contains(rust, ".as_bytes()") && strings.Contains(rust, "let mut c = Rc::new(RefCell::new(Some((*b.borrow()") {
		t.Fatalf("[]byte(b) should not read b as a string:\n%s", rust)
	}
	if !strings.Contains(rust, "let mut c = Rc::new(RefCell::new((*b.borrow()).clone()));") {
		t.Fatalf("[]byte(b) should be b's slice in a new cell:\n%s", rust)
	}
}
