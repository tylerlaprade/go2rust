package main

import (
	"strings"
	"testing"
)

// string(*p) with p a pointer to a defined string type reads the newtype
// out of the cell p's handle points to, in a nil-checking method too
// (#552, string_of_pointed_defined_string).
func TestStringOfAPointedDefinedString(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type code string

func (c *code) Text() string {
	if c == nil {
		return "none"
	}
	return string(*c)
}

func main() {
	c := code("x")
	p := &c
	fmt.Println(string(*p), c.Text())
}
`)
	for _, want := range []string{
		"(*(*p.clone().borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()).clone()",
		"(*(*c.clone().borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()).clone()",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
}
