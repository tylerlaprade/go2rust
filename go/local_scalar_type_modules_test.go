package main

import (
	"strings"
	"testing"
)

func TestLocalScalarTypesSharingANameGetModulesOfTheirOwn(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type T bool

func f() {
	type T int
	var a T = 3
	fmt.Println(a + 1)
}

func g() {
	type T string
	var s T = "x"
	fmt.Println(s + "y")
}

func main() {
	f()
	g()
	fmt.Println(T(true))
}
`)
	for _, want := range []string{
		"pub mod __go_local_type_1 {",
		"pub mod __go_local_type_2 {",
		"use self::__go_local_type_1::*;",
		"use self::__go_local_type_2::*;",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
	if strings.Contains(rust, "type T = Rc<RefCell<Option<i64>>>") || strings.Contains(rust, "type T = Rc<RefCell<Option<String>>>") {
		t.Fatalf("a local T should be a newtype, not an alias of its cell:\n%s", rust)
	}
}

func TestLocalScalarTypeInANestedBlockGivesTheNameBack(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func main() {
	type step string
	if true {
		type step float64
		var s step = 2.5
		fmt.Println(s)
	}
	f := func() step { return step("after") }
	fmt.Println(f())
}
`)
	if !strings.Contains(rust, `Some(step(Rc::new(RefCell::new(Some("after".to_string())))))`) || strings.Contains(rust, `Some("after".to_string())))) as f64`) {
		t.Fatalf("step after the block is the string type, not the block's float64:\n%s", rust)
	}
}

// TestLocalTypeDeclaredAfterAUseOfItsNameGetsANestedBlock checks that a
// call to a package function before a local type of its name keeps naming
// the function: the type's import is in a block of the statements after
// its declaration (#507).
func TestLocalTypeDeclaredAfterAUseOfItsNameGetsANestedBlock(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func measure(n int) int { return n + 100 }

func main() {
	fmt.Println(measure(1))
	type measure int
	var m measure = 2
	fmt.Println(m)
}
`)
	call := strings.Index(rust, "measure(Rc::new(RefCell::new(Some(1))))")
	use := strings.Index(rust, "{\n        #[allow(unused_imports)] use self::__go_local_type_1::*;")
	if call < 0 || use < 0 || call > use {
		t.Fatalf("the call should come before a nested block that imports the local type:\n%s", rust)
	}
}

// TestLocalTypeInACaseGivesTheNameBackAfterTheSwitch checks that a case's
// local type is in a block of its own, whose end gives the outer type of
// its name back (#507).
func TestLocalTypeInACaseGivesTheNameBackAfterTheSwitch(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func main() {
	type step string
	var v any = 1
	switch v.(type) {
	case int:
		type step float64
		var s step = 1.5
		fmt.Println(s)
	}
	f := func() step { return step("after") }
	fmt.Println(f())
}
`)
	if !strings.Contains(rust, `Some(step(Rc::new(RefCell::new(Some("after".to_string())))))`) || strings.Contains(rust, `Some("after".to_string())))) as f64`) {
		t.Fatalf("step after the switch is the string type:\n%s", rust)
	}
}

// TestLocalTypeShadowingAStringerHasNoStringMethod checks that a local type
// named like a package type with a String method is formatted as a number:
// it has no methods (#507).
func TestLocalTypeShadowingAStringerHasNoStringMethod(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Level int

func (l Level) String() string { return "L" }

func main() {
	type Level int
	fmt.Println(Level(3))
}
`)
	module := rust[strings.Index(rust, "pub mod __go_local_type_1 {"):]
	if strings.Contains(module, "self.string()") {
		t.Fatalf("the local Level has no String method:\n%s", module)
	}
}

// TestConstantRangeBoundOfDefinedIntegerIsTheInteger checks that const n
// Steps = 3 bounds a range as the integer 3, with Steps keys (#507).
func TestConstantRangeBoundOfDefinedIntegerIsTheInteger(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Steps int

func main() {
	const n Steps = 3
	for i := range n {
		fmt.Println(i)
	}
}
`)
	if !strings.Contains(rust, "for i in (0..(3)).map(|__range_value| Steps(") {
		t.Fatalf("the bound should be the integer 3:\n%s", rust)
	}
}
