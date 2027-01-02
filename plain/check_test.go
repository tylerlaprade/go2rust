package plain

import (
	"fmt"
	"go/ast"
	"go/importer"
	"go/parser"
	"go/token"
	"go/types"
	"strings"
	"testing"

	"golang.org/x/tools/go/packages"
)

func checked(t *testing.T, sources ...string) *packages.Package {
	t.Helper()
	return checkedWith(t, types.Config{Importer: importer.Default()}, sources...)
}

type withPackage struct {
	types.Importer
	own *types.Package
}

func (w withPackage) Import(path string) (*types.Package, error) {
	if path == w.own.Path() {
		return w.own, nil
	}
	return w.Importer.Import(path)
}

func checkedWith(t *testing.T, conf types.Config, sources ...string) *packages.Package {
	t.Helper()
	fs := token.NewFileSet()
	var syntax []*ast.File
	for i, source := range sources {
		name := "example.go"
		if i > 0 {
			name = fmt.Sprintf("example%d.go", i)
		}
		file, err := parser.ParseFile(fs, name, source, parser.ParseComments)
		if err != nil {
			t.Fatal(err)
		}
		syntax = append(syntax, file)
	}
	info := &types.Info{
		Types: map[ast.Expr]types.TypeAndValue{}, Defs: map[*ast.Ident]types.Object{}, Uses: map[*ast.Ident]types.Object{},
		Selections: map[*ast.SelectorExpr]*types.Selection{}, Implicits: map[ast.Node]types.Object{}, Scopes: map[ast.Node]*types.Scope{}, FileVersions: map[*ast.File]string{}, Instances: map[*ast.Ident]types.Instance{},
	}
	conf.Sizes = types.SizesFor("gc", "amd64")
	pkg, err := conf.Check(syntax[0].Name.Name, fs, syntax, info)
	if err != nil {
		t.Fatal(err)
	}
	return &packages.Package{Name: pkg.Name(), PkgPath: pkg.Path(), Types: pkg, TypesInfo: info, TypesSizes: conf.Sizes, Syntax: syntax, Fset: fs}
}

func TestReportsEveryPlaceInSourceOrder(t *testing.T) {
	p := checked(t, `package main
import "regexp"
func f() { f() }
func main() {
 regexp.QuoteMeta(""); regexp.QuoteMeta("bad")
 if true {
  f()
  f()
 }
 go f()
}`)
	reasons := Check(p)
	all := inspect(p).whys
	for i, r := range all {
		if i > 0 && r.Position.Offset < all[i-1].Position.Offset {
			t.Fatalf("out of order: %v", reasons)
		}
	}
	for _, want := range []string{"example.go:2: it imports regexp", "example.go:10: it starts a goroutine"} {
		if !strings.Contains(strings.Join(reasons, "\n"), want) {
			t.Errorf("missing %q in %q", want, reasons)
		}
	}
	if strings.Count(strings.Join(reasons, "\n"), "it uses regexp.QuoteMeta") != 2 {
		t.Errorf("lost a call in %q", reasons)
	}
}

func TestLargeUnsignedShift(t *testing.T) {
	for _, op := range []string{"<<", ">>", "<<=", ">>="} {
		code := "x " + op + " uint64(1<<63)"
		if !strings.HasSuffix(op, "=") {
			code = "fmt.Println(" + code + ")"
		}
		for _, value := range []string{"uint64(5)", "int64(-10)"} {
			t.Run(value+op, func(t *testing.T) {
				writes(t, "func main(){ x:="+value+";"+code+";fmt.Println(x, x+1) }", "")
			})
		}
	}
}

func TestImplicitDiscardsKeepWarnings(t *testing.T) {
	for _, code := range []string{
		`os.Remove("absent")`, `defer os.Remove("absent")`, `os.Mkdir("dir",0755)`,
		`strconv.Atoi("bad")`, `fmt.Scanln()`, `var n int;fmt.Scan(&n)`,
		`f,err:=os.Create("file");if err!=nil{return};defer f.Close();w:=bufio.NewWriter(f);w.WriteString("x");w.Flush()`,
	} {
		t.Run(code, func(t *testing.T) {
			var imports string
			for _, path := range []string{"bufio", "os", "strconv"} {
				if strings.Contains(code, path+".") {
					imports += "import " + fmt.Sprintf("%q", path) + ";"
				}
			}
			out := Emit(checked(t, `package main;import "fmt";`+imports+"func main(){"+code+";fmt.Println(1)}"))
			if len(out.Refusals) > 0 {
				t.Fatal(out.Refusals)
			}
			rust := out.Files[0].Rust
			if strings.Contains(rust, "let _ =") || strings.Contains(rust, "drop(remove(") {
				t.Error(rust)
			}
		})
	}
	writes(t, `func main(){_,_=strconv.Atoi("bad");fmt.Println(1)}`, "let _ =")
}

func TestMethodAndPackageFunctionWithTheSameName(t *testing.T) {
	p := checked(t, `package main; import "strings"; func main(){r:=strings.NewReplacer("a","b");println(r.Replace("a"))}`)
	if len(Emit(p).Refusals) == 0 {
		t.Fatal("mistook Replacer.Replace for strings.Replace")
	}
}

func TestLibraryMethodNames(t *testing.T) {
	p := checked(t, `package main
import ("strings"; "os"; "time"; "log"; "math/rand"; "io/fs")
func calls(f *os.File, root *os.Root, l *log.Logger, r *rand.Rand, t time.Time, s *strings.Reader, i fs.FileInfo) {
    os.Chmod("x",0)
    f.Chmod(0)
    (*os.File).Chmod(f,0)
    root.Chmod("x",0)
    os.Stat("x")
    f.Stat()
    root.Stat("x")
    root.ReadFile("x")
    os.ReadFile("x")
    log.Println("x")
    l.Println("x")
    rand.Intn(1)
    r.Intn(1)
    rand.Seed(1)
    r.Seed(1)
    time.Unix(0,0)
    t.Unix()
    s.Read(nil)
    f.Read(nil)
    i.Size()
}
func main(){}`)
	j := &judge{Package: p}
	var got []string
	for node := range ast.Preorder(p.Syntax[0]) {
		if c, ok := node.(*ast.CallExpr); ok {
			got = append(got, j.functionName(c))
		}
	}
	const want = "os.Chmod os.File.Chmod os.File.Chmod os.Root.Chmod os.Stat os.File.Stat os.Root.Stat os.Root.ReadFile os.ReadFile log.Println log.Logger.Println math/rand.Intn math/rand.Rand.Intn math/rand.Seed math/rand.Rand.Seed time.Unix time.Time.Unix strings.Reader.Read os.File.Read io/fs.FileInfo.Size"
	if strings.Join(got, " ") != want {
		t.Fatal(got)
	}
}

func TestPlainRecursion(t *testing.T) {
	for _, tc := range []struct{ functions, call, expected string }{
		{`func sum(n int)int{if n==0{return 0};return n+sum(n-1)}`, "sum(4)", "n + sum(n - 1)"},
		{`func even(n int)bool{if n==0{return true};return odd(n-1)};func odd(n int)bool{if n==0{return false};return even(n-1)}`, "odd(3)", "even(n - 1)"},
		{`type tree struct{n int};func(t tree)height(n int)int{if n==0{return t.n};return t.height(n-1)}`, "tree{4}.height(3)", ".height(n - 1)"},
	} {
		rust := translated(t, tc.functions+";func main(){fmt.Println("+tc.call+")}")
		if !strings.Contains(rust, tc.expected) {
			t.Errorf("missing %s in %s", tc.expected, rust)
		}
	}
}
