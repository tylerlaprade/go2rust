package main

import (
	"go/ast"
	"go/parser"
	"go/token"
	"go/types"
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

// A method expression called directly is the method call it names, so the
// loader writes it as one; a call whose receiver argument has another type,
// that passes one call's results, or whose type operand names another
// package or reads a variable, stays a call of the function.
func TestMethodExpressionCallsAreWrittenAsMethodCalls(t *testing.T) {
	src := `package main

import (
	"fmt"
	. "time"
	"time"
)

type R struct{ n int }

func (r R) Times(a int) int { return r.n * a }

func (r *R) Add(a int) { r.n += a }

func (r R) String() string { return "R" }

type Named interface{ String() string }

type G[T any] struct{}

func (G[T]) M(a int) int { return a }

func pair() (R, int) { return R{1}, 2 }

var dep [2]byte

func touch() int { return 0 }

func main() {
	r := R{2}
	_ = R.Times(r, 3)
	(*R).Add(&r, 5)
	var n Named = r
	_ = fmt.Stringer.String(n)
	_ = Named.String(n)
	_ = R.Times(pair())
	var at Time
	_ = Time.IsZero(at)
	_ = G[time.Duration].M(G[time.Duration]{}, 1)
	_ = G[[len(dep)]byte].M(G[[2]byte]{}, 2)
	_ = G[int].M(G[int]{}, 3)
	_ = G[[len([1]func() int{touch})]byte].M(G[[1]byte]{}, 4)
	var p *R
	z := 1
	_ = (*R).Times(p, 1/z)
	_ = (*R).Times(p, 3)
}
`
	fset := token.NewFileSet()
	file, err := parser.ParseFile(fset, "main.go", src, 0)
	if err != nil {
		t.Fatal(err)
	}
	ti, err := NewTypeInfo([]*ast.File{file}, fset)
	if err != nil {
		t.Fatal(err)
	}
	var got []string
	ast.Inspect(file, func(n ast.Node) bool {
		call, ok := n.(*ast.CallExpr)
		if !ok {
			return true
		}
		if _, ok := call.Fun.(*ast.SelectorExpr); !ok {
			return true
		}
		before := types.ExprString(call)
		if fun, args, ok := methodExpressionCallAsMethodCall(ti.info, ti.pkg, call); ok {
			got = append(got, before+" => "+types.ExprString(&ast.CallExpr{Fun: fun, Args: args}))
		}
		return true
	})
	want := []string{
		"R.Times(r, 3) => r.Times(3)",
		"(*R).Add(&r, 5) => (&r).Add(5)",
		"Named.String(n) => n.String()",
		"G[int].M(G[int]{}, 3) => (G[int]{}).M(3)",
		"(*R).Times(p, 3) => p.Times(3)",
	}
	if strings.Join(got, "\n") != strings.Join(want, "\n") {
		t.Fatalf("got\n%s\nwant\n%s", strings.Join(got, "\n"), strings.Join(want, "\n"))
	}
}

// A function value called with one call's results, in an expression,
// binds the results first and passes each one (review on #603).
func TestFunctionValueCallExpandsAMultiResultArgument(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

type R struct{ n int }

func (r R) Times(a int) int { return r.n * a }

func pair() (R, int) { return R{3}, 4 }

func main() {
	f := R.Times
	x := f(pair()) + 1
	y := R.Times(pair()) + 1
	_, _ = x, y
}
`)
	if strings.Count(rust, "let (__multi_arg_0, __multi_arg_1) = pair(); ") != 2 ||
		!strings.Contains(rust, "let (__multi_arg_0, __multi_arg_1) = pair(); (__f)(") {
		t.Fatalf("both calls should pass pair's two results as two arguments:\n%s", rust)
	}
	// f is read before pair runs and unwrapped after, so a nil f panics
	// only once the arguments are evaluated (review on #603).
	if !strings.Contains(rust, "= f.borrow().clone(); let (__multi_arg_0, __multi_arg_1) = pair(); let __f: ") ||
		!strings.Contains(rust, " = __f_opt.unwrap(); (__f)(") {
		t.Fatalf("f should be unwrapped after pair's results are bound:\n%s", rust)
	}
}
