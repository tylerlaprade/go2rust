package rules

import (
	"go/ast"
	"go/parser"
	"go/token"
	"go/types"
	"strings"
	"testing"
)

func TestTrampolinesNameTheSymbolGoLinks(t *testing.T) {
	const intel, others = `#[cfg_attr(target_arch = "x86_64", link_name = "`, `#[cfg_attr(not(target_arch = "x86_64"), link_name = "`
	for symbol, want := range map[string][]string{
		"open":      {`#[link_name = "open"]`},
		"fdopendir": {intel + `fdopendir$INODE64")]`, others + `fdopendir")]`},
		"readdir_r": {intel + `readdir_r$INODE64")]`, others + `readdir_r")]`},
		"getfsstat": {intel + `getfsstat$INODE64")]`, others + `getfsstat")]`},
	} {
		src := "package p\n\n//go:cgo_import_dynamic libc_" + symbol + " " + symbol + " \"/usr/lib/libSystem.B.dylib\"\nfunc libc_" + symbol + "_trampoline()\n"
		f, err := parser.ParseFile(token.NewFileSet(), "p.go", src, parser.ParseComments)
		if err != nil {
			t.Fatal(err)
		}
		body := trampolineBody(f.Decls[0].(*ast.FuncDecl))
		if n := strings.Count(body, "link_name"); n != len(want) {
			t.Errorf("%s: %d link names in\n%s", symbol, n, body)
		}
		for _, line := range want {
			if !strings.Contains(body, line) {
				t.Errorf("%s: no %s in\n%s", symbol, line, body)
			}
		}
	}
}

func TestATrampolinesAddressIsTheSymbolGoLinks(t *testing.T) {
	const directive = "//go:cgo_import_dynamic libc_sysctlbyname sysctlbyname \"/usr/lib/libSystem.B.dylib\""
	spec := &ast.ValueSpec{Doc: &ast.CommentGroup{List: []*ast.Comment{{Text: directive}}}}
	pkg := types.NewPackage("p", "p")
	address := types.NewVar(token.NoPos, pkg, "libc_sysctlbyname_trampoline_addr", types.Typ[types.Uintptr])
	if value := trampolineAddress(spec, address); !strings.Contains(value, `#[link_name = "sysctlbyname"]`) || !strings.Contains(value, "gort::Uintptr(&raw const libc_sysctlbyname as usize)") {
		t.Errorf("the address is written %q", value)
	}
	if value := trampolineAddress(spec, types.NewVar(token.NoPos, pkg, "libc_open_trampoline_addr", types.Typ[types.Uintptr])); value != "" {
		t.Errorf("another function's address is written %q", value)
	}
}
