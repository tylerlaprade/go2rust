package main

import (
	"strings"
	"testing"
)

// x.(Named) for x ranging over a []Describer puts the result in a cell of
// its own, so nm.Name() reads the interface out of that cell; the range
// variable's info, copied to nm, made the call treat nm as bare.
func TestInterfaceAssertionOnRangeVariableGivesAWrappedResult(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Named interface{ Name() string }

type Describer interface {
	Named
	Describe() string
}

type Base struct{ ID int }

func (b Base) Name() string     { return fmt.Sprintf("base-%d", b.ID) }
func (b Base) Describe() string { return "I am " + b.Name() }

func main() {
	ds := []Describer{Base{1}, Base{2}}
	for _, x := range ds {
		if nm, ok := x.(Named); ok {
			fmt.Println("named:", nm.Name())
		}
	}
}
`)
	if !strings.Contains(rust, "{ let __recv = (*nm.borrow().as_ref().unwrap()).clone(); let __result = __recv.name(); __result }") {
		t.Fatalf("nm.Name() should read nm out of its cell:\n%s", rust)
	}
}
