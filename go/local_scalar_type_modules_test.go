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
