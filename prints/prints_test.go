package prints

import (
	"go/ast"
	"go/importer"
	"go/parser"
	"go/token"
	"go/types"
	"testing"
)

const declared = `
type plain struct { a int; b []string; c map[string]float64 }
type holder struct { v any }
type list struct { next *list }
type tree []tree
type named string
func (named) String() string { return "" }
type byPointer int
func (*byPointer) String() string { return "" }
type failed struct{}
func (failed) Error() string { return "" }
var (
	i int; s string; f float64; b []byte; c complex128; r rune; a any; e error; q *int; ch chan int; u unsafe.Pointer
	p plain; pp *plain; h holder; l list; t tree; n named; ns []named; bp byPointer; bpp *byPointer; x failed; m map[plain2]bool
	args []any; format string; fn func()
)
type plain2 struct { k [2]int }
func two() (int, string) { return 0, "" }
func withError() (int, error) { return 0, nil }
`

func TestATypeSettlesWhatAPrintWrites(t *testing.T) {
	for body, want := range map[string]bool{
		`fmt.Println()`: true,
		`fmt.Println(i, s, f, b, r, 1, 2.5, "x")`:   true,
		`fmt.Println(p, pp, m, []plain{p})`:         true,
		`fmt.Println(two())`:                        true,
		`fmt.Println(bp)`:                           true,
		`defer fmt.Println(i)`:                      true,
		`go fmt.Print(i)`:                           true,
		`(fmt.Println)(i)`:                          true,
		`s = fmt.Sprint(i) + fmt.Sprintf("%5d", i)`: true,
		`s = fmt.Sprintln(a)`:                       false,
		`fmt.Println(withError())`:                  false,
		`fmt.Println(a)`:                            false,
		`fmt.Println(e)`:                            false,
		`fmt.Println(nil)`:                          false,
		`fmt.Println(c)`:                            false,
		`fmt.Println(q)`:                            false,
		`fmt.Println(ch)`:                           false,
		`fmt.Println(fn)`:                           false,
		`fmt.Println(u)`:                            false,
		`fmt.Println(h)`:                            false,
		`fmt.Println(l)`:                            false,
		`fmt.Println(t)`:                            false,
		`fmt.Println(n)`:                            false,
		`fmt.Println(ns)`:                           false,
		`fmt.Println(bpp)`:                          false,
		`fmt.Println(x)`:                            false,
		`fmt.Println(args...)`:                      false,
		`_, _ = fmt.Println(i)`:                     false,
		`fn := fmt.Println; fn(i)`:                  false,
		`fmt.Errorf("x")`:                           false,
		`var _ fmt.Stringer`:                        false,
		`fmt.Printf("%d%%\n", i)`:                   true,
		`fmt.Printf("%-5s|%x|%q", s, s, s)`:         false,
		`fmt.Printf("%-5s|%x", s, b)`:               true,
		`fmt.Printf("%d", s)`:                       false,
		`fmt.Printf("%d")`:                          false,
		`fmt.Printf("%d", i, i)`:                    false,
		`fmt.Printf("%", i)`:                        false,
		`fmt.Printf("%[1]d", i)`:                    false,
		`fmt.Printf("%*d", i, i)`:                   false,
		`fmt.Printf("%1000001d", i)`:                false,
		`fmt.Printf("%.1000001d", i)`:               false,
		`fmt.Printf("%é", i)`:                       false,
		`fmt.Printf(format, i)`:                     false,
		`fmt.Printf("%v %+v", p, p)`:                true,
		`fmt.Printf("%#v", p)`:                      false,
		`fmt.Printf("%#x %#o", i, i)`:               true,
		`fmt.Printf("%U %O", i, i)`:                 false,
		`fmt.Printf("%.2f %g %e", f, f, f)`:         true,
		`fmt.Printf("%.65535f", f)`:                 true,
		`fmt.Printf("%.65536f", f)`:                 false,
		`fmt.Printf("%.2g", f)`:                     false,
		`fmt.Printf("%.2v", f)`:                     false,
		`fmt.Printf("%x", f)`:                       false,
		`fmt.Printf("%d", p)`:                       false,
		`fmt.Printf("%d", []int{i})`:                true,
		`fmt.Printf("%p", b)`:                       false,
		`fmt.Printf("%p", struct{}{})`:              false,
		`fmt.Printf("%T %T", p, n)`:                 true,
		`fmt.Printf("%T", a)`:                       false,
		`fmt.Println(i); fmt.Println(a)`:            false,
	} {
		if got := settled(t, body); got != want {
			t.Errorf("%s: settled is %v", body, got)
		}
	}
}

func TestATypeParameterSettlesNothing(t *testing.T) {
	if settled(t, "}\nfunc show[T int | named](v T) { fmt.Println(v)") {
		t.Error("a type parameter with a String method in its set is settled")
	}
}

func TestAFileThatLinksToFmtKeepsIt(t *testing.T) {
	if settled(t, "}\n//go:linkname hidden fmt.newPrinter\nfunc hidden()\nfunc _() { fmt.Println(i)") {
		t.Error("a package that links to one of fmt's functions is settled")
	}
}

func settled(t *testing.T, body string) bool {
	t.Helper()
	fset := token.NewFileSet()
	file, err := parser.ParseFile(fset, "p.go", "package p\nimport (\n\t\"fmt\"\n\t\"unsafe\"\n)\n"+declared+"func body() {\n"+body+"\n}\n", parser.ParseComments)
	if err != nil {
		t.Fatal(err)
	}
	info := &types.Info{Types: map[ast.Expr]types.TypeAndValue{}, Uses: map[*ast.Ident]types.Object{}}
	config := types.Config{Importer: importer.Default(), Error: func(error) {}}
	config.Check("p", fset, []*ast.File{file}, info)
	return Settled(info, []*ast.File{file})
}
