package main

import (
	"strings"
	"testing"
)

// R.Times(r, 3) calls the method expression's function, whose first
// parameter is the receiver, not a method of a value named R (#593).
func TestMethodExpressionCalledDirectlyCallsItsFunction(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

type R struct{ n int }

func (r R) Times(a int) int { return r.n * a }

func main() {
	r := R{2}
	_ = R.Times(r, 3)
}
`)
	if strings.Contains(rust, "R.borrow()") {
		t.Fatalf("R is a type, not a receiver:\n%s", rust)
	}
	if !strings.Contains(rust, "{ let __f = Rc::new(move |__arg0: ") || !strings.Contains(rust, "; (__f)(") {
		t.Fatalf("R.Times(r, 3) should call the method expression's function:\n%s", rust)
	}
}

// The methods of a defined function type are implemented for its cell: a
// method value keeps the function in a cell of its own, and a method
// expression and a method of a field call the method on the cell (#592).
func TestDefinedFunctionTypeMethodValuesKeepTheCell(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

type Op func(int) int

func (o Op) Twice(a int) int { return o(o(a)) }

type holder struct{ op Op }

func main() {
	op := Op(func(a int) int { return a + 1 })
	f := op.Twice
	g := Op.Twice
	h := holder{op}
	_, _, _ = f(1), g(op, 1), h.op.Twice(1)
}
`)
	for _, want := range []string{
		"{ let mut __recv = { let __func_value = ",
		"let __recv = __arg0.clone(); let __result = __recv.twice(",
		".op.clone(); let __result = __recv.twice(",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
}
