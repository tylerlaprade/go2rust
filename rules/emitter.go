// Package rules writes Rust for Go: one rule for each Go construct, as
// docs/translation_rules.md specifies. A rule sees its own syntax node and
// the facts of section 0 (package facts), and nothing else; design_test.go
// enforces that.
package rules

import (
	"crypto/sha256"
	"encoding/base32"
	"fmt"
	"go/ast"
	"go/token"
	"go/types"
	"slices"
	"sort"
	"strings"
	"unicode"
	"unicode/utf8"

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

const fileHeader = "// Translated from Go by go2rust.\n\n"

// File writes one Go file as a Rust module file.
func (e *Emitter) File(f *ast.File, module string) (program, tables string) {
	program, tables = e.MarkedFile(f, module)
	return WithoutPlainMarks(program), WithoutPlainMarks(tables)
}

func (e *Emitter) MarkedFile(f *ast.File, module string) (program, tables string) {
	var b, support strings.Builder
	uses, seen := "", map[string]bool{}
	for _, imp := range f.Imports {
		if use := e.importDecl(imp); use != "" && !seen[use] {
			seen[use] = true
			uses += commentMark(imp.Pos()) + use + trailingMark(imp.Pos(), imp.End())
		}
	}
	open, constants := "", false
	for _, d := range f.Decls {
		e.tmp = 0
		if m, ok := d.(*ast.FuncDecl); ok && isPointerMethod(e.signatureOf(m)) {
			if group := e.gathered(f, m); len(group) > 0 && group[0] == m {
				b.WriteString(closeImpl(open))
				open, constants = "", false
				methods, extra := e.methodsDecl(f, module, m)
				b.WriteString(methods)
				support.WriteString(extra)
			}
			continue
		}
		decl, extra := e.decl(d)
		support.WriteString(extra)
		if decl == "" {
			continue
		}
		if constants && !isConstants(d) {
			b.WriteString("\n")
		}
		constants = isConstants(d)
		if impl := e.methodsOf(d); impl != open {
			b.WriteString(closeImpl(open))
			if impl != "" {
				b.WriteString(impl + " {\n")
			}
			open = impl
		}
		b.WriteString(decl)
	}
	b.WriteString(closeImpl(open))
	header := fileHeader + packageMark(f.Package) + e.prelude(b.String()) + "use super::*;\n" + uses + "\n"
	return header + b.String(), support.String()
}

func isConstants(d ast.Decl) bool {
	group, ok := d.(*ast.GenDecl)
	return ok && group.Tok == token.CONST
}

func closeImpl(open string) string {
	if open == "" {
		return ""
	}
	return "}\n\n"
}

func (e *Emitter) TypeTables(tables string) string {
	return fileHeader + e.prelude(tables) + "use super::*;\n\n" + tables
}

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
	pkg := pkgName.Imported()
	qualifier := e.pkgQualifier(pkg)
	crate := CrateName(pkg.Path())
	if qualifier == crate {
		return ""
	}
	return useLine(crate, qualifier)
}

func useLine(module, name string) string {
	if strings.HasSuffix(module, "::"+name) {
		return "use " + module + ";\n"
	}
	return fmt.Sprintf("use %s as %s;\n", module, name)
}

// CrateName is the Rust crate that holds a Go package.
func CrateName(path string) string {
	if strings.HasPrefix(path, runtimeModule) {
		return path
	}
	name, plain := cratePrefix+Underscored(path), madeOfWords(path, "/")
	if host, below, _ := strings.Cut(path, "/"); strings.Contains(host, ".") {
		name = cratePrefix + Underscored(host) + "__" + Underscored(strings.ReplaceAll(below, "-", "__"))
		plain = madeOfWords(host, ".") && madeOfWords(below, "/-")
	}
	if plain && len(name) <= longestCrateName {
		return name
	}
	return cratePrefix + "_" + Shortened(path, longestCrateName-len(cratePrefix)-1)
}

const (
	cratePrefix      = "go_"
	runtimeModule    = "gort::"
	longestCrateName = 50
)

func isLetterOrDigit(r rune) bool {
	return r < utf8.RuneSelf && (unicode.IsLetter(r) || unicode.IsDigit(r))
}

func madeOfWords(text, separators string) bool {
	first := separators[:1]
	for _, other := range separators[1:] {
		text = strings.ReplaceAll(text, string(other), first)
	}
	return !slices.ContainsFunc(strings.Split(text, first), func(word string) bool {
		return word == "" || strings.ContainsFunc(word, func(r rune) bool { return !isLetterOrDigit(r) })
	})
}

func Underscored(text string) string {
	return strings.Map(func(r rune) rune {
		if isLetterOrDigit(r) {
			return r
		}
		return '_'
	}, text)
}

// Shortened is the readable end of a text and a hash of the whole.
func Shortened(text string, longest int) string { return shortened(text, text, longest) }

func TestCrateName(path, build string) string {
	return cratePrefix + "_" + shortened(path, build, longestCrateName-len(cratePrefix)-1)
}

func shortened(text, whole string, longest int) string {
	sum := sha256.Sum256([]byte(whole))
	hash := strings.ToLower(base32.StdEncoding.EncodeToString(sum[:]))[:10]
	end := strings.Trim(Underscored(text), "_")
	if room := longest - len(hash) - 1; len(end) > room {
		end = end[len(end)-room:]
		if _, words, ok := strings.Cut(end, "_"); ok {
			end = words
		}
	}
	return end + "_" + hash
}

const ModuleSuffix = "_go"

const TypeTablesFile = "types.rs"

// decl writes a top-level declaration.
func (e *Emitter) decl(d ast.Decl) (string, string) {
	switch d := d.(type) {
	case *ast.FuncDecl:
		return e.funcDecl(d), ""
	case *ast.GenDecl:
		return e.genDecl(d)
	}
	return unsupported("declaration", d), ""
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
	return strings.HasPrefix(s, cratePrefix) || strings.HasSuffix(s, ModuleSuffix) || isRuntimeName(s) || isRustName(s) || isEmitterName(s)
}

func isRuntimeName(s string) bool {
	switch s {
	case "C128", "C64", "Chan", "Global", "GoBytes", "GoEq", "GoHash", "GoInteger", "GoInterface", "GoNeg", "GoNum",
		"GoNumber", "GoNumeric", "GoOrdered", "GoRunes", "GoString", "GoType", "GoUnder", "GoValue", "Iface",
		"NonEmpty", "Ptr", "RecvChan", "SendChan", "UPtr", "Variadic", "Zero",
		"copy_string", "defer_scope", "error", "nil", "panic", "select":
		return true
	}
	return false
}

func isMethodOfPtr(name string) bool {
	switch name {
	case "base", "cast", "clone", "field", "into", "is_nil", "itself", "load", "load_receiver", "probe",
		"project", "raw", "store", "to_set", "try_into", "whole", "with", "with_mut":
		return true
	}
	return false
}

func isMethodOfIface(name string) bool {
	switch name {
	case "assert", "assert_from", "assert_iface", "assert_iface_ok", "assert_ok", "clone", "data_ptr",
		"downcast", "dynamic", "equals", "get", "implements", "into", "is", "is_nil", "is_type", "itab",
		"lacks", "method", "receiver", "to", "to_any", "try_into", "ty", "val", "val_opt", "value_addr",
		"value_box", "word_gc_holds":
		return true
	}
	return false
}

func isRustName(s string) bool {
	switch s {
	case "bool", "u8", "u16", "u32", "u64", "usize", "i8", "i16", "i32", "i64", "isize", "f32", "f64",
		"Fn", "Send", "Sync", "Some", "None",
		"std", "gort":
		return true
	}
	return false
}

func isEmitterName(s string) bool {
	switch s {
	case "defers", "body_defers", "range_defers", "range_exit", "range_state", "_flush",
		// What a function that calls recover found on entry.
		"recover_frame":
		return true
	}
	return false
}

// Ident is the Rust name of a Go identifier, as the rules write it.
func Ident(name string) string {
	return ident(name)
}

func ident(name string) string {
	if id := memberIdent(name); id != name {
		return id
	}
	if isReservedName(name) {
		return name + "_"
	}
	return name
}

func localIdent(name string) string {
	if id := memberIdent(name); id != name {
		return id
	}
	if strings.HasPrefix(name, cratePrefix) || isEmitterName(name) {
		return name + "_"
	}
	switch name {
	case "main_go", "copy_string", "defer_scope", "select", "Some", "None", "Ok", "Err", "error", "nil", "Variadic":
		return name + "_"
	}
	return name
}

func memberIdent(name string) string {
	switch name {
	case "self", "Self", "super", "crate":
		return name + "_"
	}
	if isRustKeyword(name) {
		return "r#" + name
	}
	name = facts.Spelling(name)
	if n := trailingUnderscores(name); n > 0 && name != "_" {
		return name + strings.Repeat("_", n+1)
	}
	return name
}

func hidingName(name string) string {
	name = facts.Spelling(name)
	return name + strings.Repeat("_", trailingUnderscores(name)+2)
}

func trailingUnderscores(name string) int {
	return len(name) - len(strings.TrimRight(name, "_"))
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
		if tn.Parent() == types.Universe {
			return tn.Name()
		}
		name := ident(obj.Name())
		if tn.Parent() != e.pkg.Scope() {
			name = localTypeIdent(obj.Name())
		}
		if n := hiddenLocalTypes(tn); n > 0 {
			// It hides n types of its name declared in blocks around
			// it, which the Rust of its block may still name, as the
			// type of a value made outside it.
			name += fmt.Sprintf("_local_%d_", n)
		} else if localHidesPackageName(tn) {
			name += "_local_"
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
	if imported && others == 0 && e.pkg.Scope().Lookup(p.Name()) == nil {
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
