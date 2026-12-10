package rules

import (
	"fmt"
	"go/ast"
	"go/types"
	"sort"
	"strings"
)

// CrateRoot writes the root of a package's crate: its file modules and
// the package initializer (imports first, then variables in Go's order,
// then the init functions).
func (e *Emitter) CrateRoot(mods []string, inits []*types.Initializer, imports []string) string {
	var b strings.Builder
	b.WriteString("// Translated from Go by go2rust.\n")
	b.WriteString("#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_variables, unused_parens, unreachable_code, dead_code, unused_imports, unused_braces, clippy::all)]\n\n")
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
	// The package's unnamed struct types, each a Rust struct.
	for _, st := range e.anonStructs() {
		b.WriteString("\n" + e.anonStructDecl(st))
	}
	b.WriteString("\n/// The package initializer: the imported packages', then the\n/// package's variables in Go's order, then its init functions.\n")
	b.WriteString("pub fn init() {\n    static DONE: std::sync::Once = std::sync::Once::new();\n    DONE.call_once(|| {\n")
	for _, imp := range imports {
		fmt.Fprintf(&b, "        %s::init();\n", CrateName(imp))
	}
	for _, in := range inits {
		fmt.Fprintf(&b, "        %s();\n", initializerName(in))
	}
	for _, name := range e.initFuncs() {
		fmt.Fprintf(&b, "        %s();\n", name)
	}
	b.WriteString("    });\n}\n")
	return b.String()
}

// ProgramEntry is the Rust main of package main: initialize, then run
// Go's main.
func ProgramEntry() string {
	return "\nfn main() {\n    gort::run_main(|| {\n        init();\n        main_go();\n    })\n}\n"
}

// initializerName names the function that runs one initializer.
func initializerName(in *types.Initializer) string {
	return "init_" + in.Lhs[0].Name() + fmt.Sprintf("_%d", in.Lhs[0].Pos())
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

// initFuncs are the package's init functions in source order, by the
// names funcDecl gives them.
func (e *Emitter) initFuncs() []string {
	var poss []int
	for node := range e.facts.Funcs {
		if fd, ok := node.(*ast.FuncDecl); ok && fd.Recv == nil && fd.Name.Name == "init" {
			poss = append(poss, int(fd.Pos()))
		}
	}
	sort.Ints(poss)
	var names []string
	for _, p := range poss {
		names = append(names, fmt.Sprintf("init_%d", p))
	}
	return names
}

func indent(s, pre string) string {
	lines := strings.Split(strings.TrimRight(s, "\n"), "\n")
	for i, l := range lines {
		lines[i] = pre + l
	}
	return strings.Join(lines, "\n") + "\n"
}
