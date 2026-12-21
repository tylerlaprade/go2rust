package rules

import (
	"fmt"
	"go/ast"
	"go/token"
	"go/types"
	"sort"
	"strings"
)

// CrateRoot writes the root of a package's crate: its file modules and
// the package initializer (imports first, then variables in Go's order,
// then the init functions).
func (e *Emitter) CrateRoot(mods []string, inits []*types.Initializer, imports []string, runtimeAdapter string) string {
	var b strings.Builder
	b.WriteString("// Translated from Go by go2rust.\n")
	b.WriteString("#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_variables, unused_parens, unreachable_code, arithmetic_overflow, unconditional_panic, dead_code, unused_imports, unused_braces, clippy::all)]\n\n")
	b.WriteString("use gort::prelude::*;\n")
	// The imported packages by name, for the declarations below.
	named := map[string]bool{}
	for _, imp := range e.pkg.Imports() {
		if imp.Path() == "unsafe" || named[imp.Name()] {
			continue
		}
		named[imp.Name()] = true
		fmt.Fprintf(&b, "use %s as %s;\n", CrateName(imp.Path()), ident(imp.Name()))
	}
	b.WriteString("\n")
	for _, m := range mods {
		fmt.Fprintf(&b, "mod %s;\npub use %s::*;\n", m, m)
	}
	if runtimeAdapter != "" {
		fmt.Fprintf(&b, "#[path = %q]\nmod runtime_adapter;\n", runtimeAdapter)
	}
	// The package's unnamed struct types, each a Rust struct, and its
	// unnamed interface types with methods, each a newtype of Iface.
	for _, t := range e.shapes() {
		switch t := t.(type) {
		case *types.Struct:
			b.WriteString("\n" + e.anonStructDecl(t))
		case *types.Interface:
			b.WriteString("\n" + e.interfaceDecl(anonIface(t), t, nil))
		}
	}
	if links := e.typeLinks(); len(links) > 0 {
		b.WriteString("\n/// The package's unnamed types, which reflect finds by their strings\n/// (gort::abi::typelinks).\n#[used]\n#[link_section = \"go_types\"]\n")
		fmt.Fprintf(&b, "static GO_TYPES: [fn() -> &'static gort::Type; %d] = [\n", len(links))
		for _, t := range links {
			fmt.Fprintf(&b, "    <%s as GoType>::go_type,\n", e.rustType(t))
		}
		b.WriteString("];\n")
	}
	b.WriteString("\n/// The package initializer: the imported packages', then the\n/// package's variables in Go's order, then its init functions.\n")
	b.WriteString("pub fn init() {\n    static DONE: std::sync::Once = std::sync::Once::new();\n    DONE.call_once(|| {\n")
	if runtimeAdapter != "" {
		b.WriteString("        runtime_adapter::install();\n")
	}
	for _, imp := range imports {
		fmt.Fprintf(&b, "        %s::init();\n", CrateName(imp))
	}
	for _, in := range inits {
		fmt.Fprintf(&b, "        %s();\n", e.initializerName(in))
	}
	for i := range e.initFuncs() {
		fmt.Fprintf(&b, "        init_%d();\n", i+1)
	}
	b.WriteString("    });\n}\n")
	return b.String()
}

// ProgramEntry is the Rust main of package main: initialize, then run
// Go's main.
func ProgramEntry() string {
	return "\nfn main() {\n    gort::run_main(|| {\n        init();\n        main_go();\n    })\n}\n"
}

// initializerName names the function that runs one initializer:
// init_ and the variable's name, or init_blank_ and the initializer's
// place in Go's order for var _ = x.
func (e *Emitter) initializerName(in *types.Initializer) string {
	if n := in.Lhs[0].Name(); n != "_" {
		return "init_" + n
	}
	for i, x := range e.facts.Types.InitOrder {
		if x == in {
			return fmt.Sprintf("init_blank_%d", i)
		}
	}
	return "init_blank"
}

// initializer assigns package variables their initial values.
func (e *Emitter) initializer(in *types.Initializer) string {
	if len(in.Lhs) == 1 {
		v := in.Lhs[0]
		if v.Name() == "_" {
			return "let _ = " + e.convert(in.Rhs, v.Type()) + ";\n"
		}
		return e.writeVar(v, e.convert(in.Rhs, v.Type())) + ";\n"
	}
	var tmps []string
	for range in.Lhs {
		tmps = append(tmps, e.fresh("v"))
	}
	var b strings.Builder
	fmt.Fprintf(&b, "let (%s) = %s;\n", strings.Join(tmps, ", "), e.tupleExpr(in.Rhs, len(in.Lhs)))
	for i, v := range in.Lhs {
		if v.Name() == "_" {
			continue
		}
		b.WriteString(e.writeVar(v, e.convertValue(tmps[i], e.tupleElemType(in.Rhs, i), v.Type())) + ";\n")
	}
	return b.String()
}

// initFuncs are the package's init functions in source order: init_1,
// init_2, … in Rust.
func (e *Emitter) initFuncs() []*ast.FuncDecl {
	var fs []*ast.FuncDecl
	for node := range e.facts.Funcs {
		if fd, ok := node.(*ast.FuncDecl); ok && fd.Recv == nil && fd.Name.Name == "init" {
			fs = append(fs, fd)
		}
	}
	sort.Slice(fs, func(i, j int) bool { return e.before(fs[i].Pos(), fs[j].Pos()) })
	return fs
}

// before orders two positions in the package's source: by file, in the
// order the files were given, then within the file. token.Pos alone
// orders files as the loader happened to read them.
func (e *Emitter) before(a, b token.Pos) bool {
	fa, fb := e.fileIndex(a), e.fileIndex(b)
	if fa != fb {
		return fa < fb
	}
	return a < b
}

// fileIndex is the index of the file holding pos among the package's
// files: their scopes are the package scope's children, in order.
func (e *Emitter) fileIndex(pos token.Pos) int {
	for i := 0; i < e.pkg.Scope().NumChildren(); i++ {
		if e.pkg.Scope().Child(i).Contains(pos) {
			return i
		}
	}
	return -1
}

func indent(s, pre string) string {
	lines := strings.Split(strings.TrimRight(s, "\n"), "\n")
	for i, l := range lines {
		lines[i] = pre + l
	}
	return strings.Join(lines, "\n") + "\n"
}
