package rules

import (
	"go/ast"
	"go/importer"
	"go/parser"
	"go/token"
	"go/types"
	"os"
	"os/exec"
	"path/filepath"
	"strconv"
	"strings"
	"testing"

	"go2rust/facts"
)

func emitTypes(t *testing.T, src string) string {
	t.Helper()
	program, tables := emitFile(t, src)
	return unplaced(program) + tables
}

func emitFile(t *testing.T, src string) (program, tables string) {
	t.Helper()
	fset := token.NewFileSet()
	file, err := parser.ParseFile(fset, "p.go", src, 0)
	if err != nil {
		t.Fatal(err)
	}
	files := []*ast.File{file}
	info := &types.Info{
		Types:      map[ast.Expr]types.TypeAndValue{},
		Defs:       map[*ast.Ident]types.Object{},
		Uses:       map[*ast.Ident]types.Object{},
		Selections: map[*ast.SelectorExpr]*types.Selection{},
		Scopes:     map[ast.Node]*types.Scope{},
	}
	pkg, err := (&types.Config{Importer: importer.Default()}).Check("p", fset, files, info)
	if err != nil {
		t.Fatal(err)
	}
	return New(facts.Compute(info, files), pkg).File(file, "p_go")
}

func requireInOrder(t *testing.T, rust string, items ...string) {
	t.Helper()
	rest := rust
	for _, item := range items {
		var found bool
		_, rest, found = strings.Cut(rest, item)
		if !found {
			t.Fatalf("missing or misplaced %q in:\n%s", item, rust)
		}
	}
}

func TestTypeSupportPlacement(t *testing.T) {
	const src = `package p
type (
	Line struct{ Quantity int }
	Count int
	Valuer interface{ Value() int }
)
func (l Line) Value() int { return l.Quantity }
func Work() int {
	type Local struct{ N int }
	x := Local{1}
	{
		type Inner struct{ M int }
		x.N += Inner{2}.M
	}
	return x.N
}
func Jump(n int) int {
first:
	type Marked struct{ K int }
	n--
	if n > 0 { goto first }
	return Marked{n}.K
}
func Last() {}
`
	program, tables := emitFile(t, src)
	requireInOrder(t, program,
		"pub struct Line", "pub struct Count", "pub struct Valuer", "impl Valuer",
		"impl Line", "pub fn Work", "pub struct Local", "pub struct Inner", "Inner {",
		"go_metadata!", "struct Inner(", "return ", "go_metadata!", "struct Local(",
		"pub fn Jump", "pub struct Marked", "unreachable!()", "go_metadata!", "struct Marked(",
		"pub fn Last")
	if n := strings.Count(program, "go_metadata!"); n != 3 {
		t.Errorf("%d tables in the program's file, want the 3 of its functions' types:\n%s", n, program)
	}
	requireInOrder(t, tables, "go_metadata!", "struct Line(", "value Value() -> isize",
		"newtype Count(", "interface Valuer(")
}

const metadataProgram = `package p
var base, next, p, v, value, root, c, s, r, f, methods, actual, receiver, a0, a1 int
type Option[T comparable] struct { Key T; _ int; Value string }
func (o Option[A]) String() string { return o.Value }
func (o *Option[A]) Set(a A) { o.Key = a }
type Empty[T any] interface{}
type ID[T any] int
type Holder struct {
	ID[int]
	Option[int]
}
func update(h *Holder) *int {
	h.Set(h.Key)
	return &h.Key
}
func (i ID[A]) Big(a0,a1,a2,a3,a4,a5,a6,a7,a8,a9,a10,a11,a12,a13,a14,a15,a16,a17,a18,a19,a20,a21,a22,a23,a24,a25,a26,a27,a28,a29,a30,a31 int) {}
func (i ID[A]) Many() (int,int,int,int,int,int,int,int,int,int,int,int,int,int,int,int,int,int,int,int,int,int,int,int,int,int,int,int,int,int,int,int,int,int,int,int,int,int,int,int,int,int,int,int,int,int,int,int,int,int,int,int,int,int,int,int,int,int,int,int,int,int,int,int,int) { panic(1) }
`

func TestMetadataRows(t *testing.T) {
	rust := emitTypes(t, metadataProgram)
	for _, row := range []string{
		"struct Option<T: [GoValue + GoEq]>", "[blank _blank1_: isize]",
		"value String() -> GoString", "pointer Set(a0_: T) -> ()",
		"interface Empty<T: [GoValue]>", "newtype ID<T: [GoValue]> marked",
		"value [opaque] Big(", "value [opaque] Many(", "promoted [opaque] Big(",
	} {
		if !strings.Contains(rust, row) {
			t.Fatalf("missing %q in:\n%s", row, rust)
		}
	}
}

func TestMetadataRejectsFieldDrift(t *testing.T) {
	dir := t.TempDir()
	rt, err := filepath.Abs("../rt")
	if err != nil {
		t.Fatal(err)
	}
	manifest := `[package]
name = "field_check"
version = "0.1.0"
edition = "2021"
[lib]
path = "lib.rs"
[dependencies]
gort = { path = ` + strconv.Quote(filepath.ToSlash(rt)) + ` }
`
	if err := os.WriteFile(filepath.Join(dir, "Cargo.toml"), []byte(manifest), 0o644); err != nil {
		t.Fatal(err)
	}
	rust := emitTypes(t, metadataProgram+`
type Changed[T any] struct { A T; B int64 }
type Added struct { N int }
type FnOnce [2]int
type Numbers []int
func head[T FnOnce | Numbers | *FnOnce](p *T) *int { return &(*p)[0] }
func pairs(a *FnOnce, b *Numbers, c **FnOnce) int { return *head(a) + *head(b) + *head(c) }
type Tag[T any] string
type Word string
func sum[T ~int | ~string](a, b T) T { return a + b }
func join(a Word, b Tag[int], c ID[int]) (Word, Tag[int], ID[int]) {
	return sum(a, a), sum(b, b), sum(c, c)
}
`)
	check := func(src string) (string, error) {
		t.Helper()
		if err := os.WriteFile(filepath.Join(dir, "lib.rs"), []byte("mod p {\n"+src+"\n}"), 0o644); err != nil {
			t.Fatal(err)
		}
		cmd := exec.Command("cargo", "check", "--manifest-path", filepath.Join(dir, "Cargo.toml"), "--jobs", "2", "--target-dir", filepath.Join(dir, "target"))
		cmd.Dir = rt
		out, err := cmd.CombinedOutput()
		return string(out), err
	}
	if out, err := check(rust); err != nil {
		t.Fatalf("unchanged declarations failed: %v\n%s", err, out)
	}
	for _, change := range []struct{ before, after, diagnostic string }{
		{"pub B: i64,", "pub B: u64,", "E0308"},
		{"pub N: isize,", "pub N: isize, pub Extra: isize,", "E0063"},
	} {
		out, err := check(strings.Replace(rust, change.before, change.after, 1))
		if err == nil || !strings.Contains(out, change.diagnostic) {
			t.Errorf("expected %s for %q, got %v:\n%s", change.diagnostic, change.after, err, out)
		}
	}
}
