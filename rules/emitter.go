// Package rules writes Rust for Go: one rule for each Go construct, as
// docs/translation_rules.md specifies. A rule sees its own syntax node and
// the facts of section 0 (package facts), and nothing else; design_test.go
// enforces that.
package rules

import (
	"fmt"
	"go/ast"
	"go/types"
	"sort"
	"strings"

	"go2rust/facts"
)

// Emitter writes the Rust for one package.
type Emitter struct {
	facts *facts.Facts
	pkg   *types.Package
	// fn is the function being written (section 0, item 3).
	fn *facts.Func
	// tmp numbers the temporaries a rule introduces.
	tmp int
}

// New returns an emitter for a type-checked package.
func New(f *facts.Facts, pkg *types.Package) *Emitter {
	return &Emitter{facts: f, pkg: pkg}
}

// File writes one Go file as a Rust module file.
func (e *Emitter) File(f *ast.File) string {
	var b strings.Builder
	b.WriteString("// Translated from Go by go2rust.\n")
	b.WriteString("#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_variables, unused_parens, unreachable_code, arithmetic_overflow, unconditional_panic, dead_code, unused_imports, clippy::all)]\n\n")
	b.WriteString("use gort::prelude::*;\n")
	b.WriteString("use super::*;\n")
	for _, imp := range f.Imports {
		b.WriteString(e.importDecl(imp))
	}
	b.WriteString("\n")
	for _, d := range f.Decls {
		e.tmp = 0
		b.WriteString(e.decl(d))
	}
	return b.String()
}

// importDecl names an imported package's crate by the name the file uses.
func (e *Emitter) importDecl(imp *ast.ImportSpec) string {
	pkgName := e.facts.Types.PkgNameOf(imp)
	if pkgName == nil {
		return ""
	}
	name := pkgName.Name()
	if name == "_" || name == "." || pkgName.Imported().Path() == "unsafe" {
		// unsafe is part of the language: its names are builtins.
		return ""
	}
	return fmt.Sprintf("use %s as %s;\n", CrateName(pkgName.Imported().Path()), ident(name))
}

// CrateName is the Rust crate that holds a Go package.
func CrateName(path string) string {
	r := strings.NewReplacer("/", "_", ".", "_", "-", "_")
	return "go_" + r.Replace(path)
}

// decl writes a top-level declaration.
func (e *Emitter) decl(d ast.Decl) string {
	switch d := d.(type) {
	case *ast.FuncDecl:
		return e.funcDecl(d)
	case *ast.GenDecl:
		return e.genDecl(d)
	}
	return unsupported("declaration", d)
}

// docComment writes a Go doc comment as a Rust one.
func docComment(g *ast.CommentGroup) string {
	if g == nil {
		return ""
	}
	var b strings.Builder
	for _, line := range strings.Split(strings.TrimRight(g.Text(), "\n"), "\n") {
		b.WriteString("/// " + line + "\n")
	}
	return b.String()
}

// unsupported is what a construct without a rule yet becomes: Rust that
// does not compile, naming the construct, so the gap is loud.
func unsupported(what string, n any) string {
	return fmt.Sprintf("compile_error!(%q)", fmt.Sprintf("go2rust: no rule yet for %s %T", what, n))
}

// fresh is the name of a new temporary that no identifier of the
// function uses.
func (e *Emitter) fresh(base string) string {
	for {
		e.tmp++
		n := fmt.Sprintf("%s%d", base, e.tmp)
		if (e.fn == nil || !e.fn.Names[n]) && (e.pkg == nil || e.pkg.Scope().Lookup(n) == nil) {
			return n
		}
	}
}

// tmpName is base itself as a temporary's name when nothing the
// function or its package declares is called that, else a fresh one.
func (e *Emitter) tmpName(base string) string {
	if (e.fn == nil || !e.fn.Names[base]) && (e.pkg == nil || e.pkg.Scope().Lookup(base) == nil) {
		return base
	}
	return e.fresh(base)
}

// ---- Names.

// rustKeywords cannot be Go identifiers' Rust spellings as they are.
func isRustKeyword(s string) bool {
	switch s {
	case "as", "async", "await", "box", "crate", "dyn", "enum", "extern", "fn", "impl", "in", "let", "loop",
		"match", "mod", "move", "mut", "priv", "pub", "ref", "self", "Self", "static", "super", "trait",
		"unsafe", "use", "where", "while", "abstract", "become", "do", "final", "macro", "override",
		"typeof", "unsized", "virtual", "yield", "try", "gen", "true", "false":
		return true
	}
	return false
}

// isReservedName reports the names the generated code uses unqualified:
// the runtime's prelude and Rust's.
func isReservedName(s string) bool {
	switch s {
	case "GoString", "Slice", "Map", "Ptr", "Func", "Iface", "Chan", "Zero", "C64", "C128", "Defers", "Variadic",
		"Option", "Some", "None", "Box", "Vec", "String", "Ok", "Err", "Result", "Clone", "Copy", "Send",
		"Sync", "Default", "PartialEq", "Eq", "Hash", "Fn", "FnMut", "FnOnce", "Drop", "Sized", "Into", "From",
		"str", "main_go",
		// The names the emitter gives its own locals: a function's
		// deferred calls, a range over a function's state, a closure's
		// parameter for the value it reaches into.
		"defers", "body_defers", "range_defers", "range_exit", "range_result", "_flush", "v_",
		// What a function that calls recover found on entry.
		"recover_frame",
		// A generic struct's marker for unused type parameters.
		"_types",
		// The emitter copies values with .clone(): a Go method of that
		// name would be called instead.
		"clone":
		return true
	}
	return false
}

// ident is a Go identifier's Rust spelling. It depends only on the name,
// so a definition and its uses always agree.
// Ident is the Rust name of a Go identifier, as the rules write it.
func Ident(name string) string {
	return ident(name)
}

func ident(name string) string {
	switch name {
	case "self", "Self", "super", "crate":
		return name + "_"
	}
	if isRustKeyword(name) {
		return "r#" + name
	}
	if isReservedName(name) {
		return name + "_"
	}
	return name
}

// objName is the Rust path of a package-level object: qualified by its
// package's crate name when another package declares it.
func (e *Emitter) objName(obj types.Object) string {
	if f, ok := obj.(*types.Func); ok && f.Name() == "main" && f.Pkg() != nil && f.Pkg().Name() == "main" && f.Parent() == f.Pkg().Scope() {
		// A program's main is main_go: Rust's main runs the program
		// (crate.go), and a call of Go's main calls main_go.
		return "main_go"
	}
	if obj.Pkg() != nil && obj.Pkg() != e.pkg && obj.Parent() == obj.Pkg().Scope() {
		return e.pkgQualifier(obj.Pkg()) + "::" + ident(obj.Name())
	}
	if tn, ok := obj.(*types.TypeName); ok {
		name := ident(obj.Name())
		if localHidesPackageName(tn) {
			// A type declared in a function is a Rust item, which the
			// whole of its block sees: named as it is, it would hide
			// the package's variable, function, type or import of that
			// name there, before its declaration too. (Not name_: a
			// variable named like the package's type is that.)
			name += "_local"
		}
		if n := hiddenLocalTypes(tn); n > 0 {
			// It hides n types of its name declared in blocks around
			// it, which the Rust of its block may still name, as the
			// type of a value made outside it.
			name += fmt.Sprintf("_%d", n)
		}
		return name
	}
	return ident(obj.Name())
}

// hiddenLocalTypes counts the types of a local type's name that blocks
// around it, in its function, declare.
func hiddenLocalTypes(tn *types.TypeName) int {
	p := tn.Pkg()
	if p == nil || tn.Parent() == nil || tn.Parent() == p.Scope() || tn.Parent() == types.Universe {
		return 0
	}
	n := 0
	for s := tn.Parent().Parent(); s != nil && s != p.Scope() && s != types.Universe; s = s.Parent() {
		if _, ok := s.Lookup(tn.Name()).(*types.TypeName); ok {
			n++
		}
	}
	return n
}

// localHidesPackageName reports a type declared in a function with the
// name of something its package declares or a file imports.
func localHidesPackageName(tn *types.TypeName) bool {
	p := tn.Pkg()
	if p == nil || tn.Parent() == nil || tn.Parent() == p.Scope() || tn.Parent() == types.Universe {
		return false
	}
	if p.Scope().Lookup(tn.Name()) != nil {
		return true
	}
	for _, imp := range p.Imports() {
		if imp.Name() == tn.Name() {
			return true
		}
	}
	return false
}

// pkgQualifier is how a file names another package: by the alias the
// crate root declares for an import, which is the package's name; by its
// crate's name when the package does not import it under a name of its
// own (a type the package reaches through another package's
// declarations, as os.FileMode is io/fs's).
func (e *Emitter) pkgQualifier(p *types.Package) string {
	imported, others := false, 0
	for _, imp := range e.pkg.Imports() {
		if imp == p {
			imported = true
		} else if imp.Name() == p.Name() {
			others++
		}
	}
	if imported && others == 0 {
		return ident(p.Name())
	}
	return CrateName(p.Path())
}

// sortedKeys returns a map's keys in order, for deterministic output.
func sortedKeys[V any](m map[string]V) []string {
	ks := make([]string, 0, len(m))
	for k := range m {
		ks = append(ks, k)
	}
	sort.Strings(ks)
	return ks
}
