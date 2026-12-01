package main

import (
	"strings"
	"testing"
)

// s += f() runs f before the variable's cell is borrowed to append to it,
// so f can assign s (#512, string_append_rhs_changes_variable).
func TestStringAppendEvaluatesItsRightHandSideFirst(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func main() {
	str := "x"
	grow := func() string { str = "y"; return "z" }
	str += grow()
	fmt.Println(str)
}
`)
	start := strings.Index(rust, "{ let __rhs = (")
	if start < 0 {
		t.Fatalf("the right-hand side is not evaluated first:\n%s", rust)
	}
	stmt := rust[start:]
	stmt = stmt[:strings.Index(stmt, "\n")]
	call := strings.Index(stmt, "(__f)()")
	borrow := strings.Index(stmt, "(*str.borrow_mut().as_mut().unwrap()).push_str(&__rhs)")
	if call < 0 || borrow < 0 || call > borrow {
		t.Fatalf("grow runs before str is borrowed:\n%s", stmt)
	}
	if strings.Contains(stmt, ").to_string();") {
		t.Fatalf("grow's result is already owned, and is not copied again:\n%s", stmt)
	}
}

// s += s copies s before s is borrowed to append to it.
func TestStringAppendOfItselfCopiesItFirst(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func main() {
	str := "x"
	str += str
	fmt.Println(str)
}
`)
	if !strings.Contains(rust, ").to_string(); (*str.borrow_mut().as_mut().unwrap()).push_str(&__rhs); }") {
		t.Fatalf("str is copied before it is borrowed:\n%s", rust)
	}
}

// *f() += g() calls f before g and keeps the handle f returns across the
// statement, for a string and for a number.
func TestCompoundAssignThroughACalledPointerCallsItFirst(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

var s = "a"
var n = 1

func getS() *string { return &s }
func getN() *int    { return &n }
func suffix() string { return "b" }
func more() int      { return 2 }

func main() {
	*getS() += suffix()
	*getN() += more()
}
`)
	for _, want := range []string{
		"{ let __target_operand_0 = get_s(); let __rhs = (",
		"let __target = __target_operand_0; (*__target.borrow_mut().as_mut().unwrap()).push_str(&__rhs); }",
		"{ let __target_operand_0 = get_n(); let __rhs = more(); let __target = __target_operand_0; let mut guard = __target.borrow_mut();",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
}

// *ps[index()] += rhs() calls index, then rhs, and only then reads
// ps[...], as gc does, so a pointer rhs stores there is the one updated.
func TestCompoundAssignThroughAnElementPointerReadsItAfterTheRHS(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

var a, b = 1, 10
var ps = []*int{&a}

func index() int { return 0 }
func rhs() int   { ps[0] = &b; return 2 }

func main() {
	*ps[index()] += rhs()
}
`)
	start := strings.Index(rust, "{ let __target_operand_0 = index();")
	if start < 0 {
		t.Fatalf("index is not called first:\n%s", rust)
	}
	stmt := rust[start:]
	stmt = stmt[:strings.Index(stmt, "\n")]
	call := strings.Index(stmt, "let __rhs = rhs();")
	read := strings.Index(stmt, "let __target = ")
	if call < 0 || read < 0 || call > read || !strings.Contains(stmt[read:], "__target_operand_0") {
		t.Fatalf("rhs runs before ps[index()] is read:\n%s", stmt)
	}
}
