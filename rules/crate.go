package rules

import (
	"fmt"
	"go/ast"
	"go/token"
	"go/types"
	"sort"
	"strings"
)

const LintHeader = "#![allow(arithmetic_overflow, clippy::all, dead_code, nonstandard_style, unconditional_panic, unreachable_code, unused_braces, unused_imports, unused_mut, unused_parens, unused_variables)]\n\n"

const crateHeader = fileHeader + LintHeader

// CrateRoot writes the root of a package's crate: its file modules and
// the package initializer (imports first, then variables in Go's order,
// then the init functions). It declares shapes, and shapesOf gives the
// module that holds each other shape it names.
func (e *Emitter) CrateRoot(mods []string, filePaths map[string]string, tables string, inits []*types.Initializer, imports []string, startPackages string, runtimeAdapter, runtimeHook string, shapes []types.Type, shapesOf map[string]string, traits []string) string {
	e.tmp = 0
	var b strings.Builder
	// The imported packages by name, for the declarations below.
	named := map[string]bool{}
	var uses []string
	for _, imp := range e.pkg.Imports() {
		if imp.Path() == "unsafe" || named[imp.Name()] || e.pkg.Scope().Lookup(imp.Name()) != nil {
			continue
		}
		named[imp.Name()] = true
		uses = append(uses, useLine(CrateName(imp.Path()), ident(imp.Name())))
	}
	for name, module := range shapesOf {
		uses = append(uses, fmt.Sprintf("use %s::%s;\n", module, name))
	}
	uses = append(uses, methodImports(methodPackages(e.facts.Types, e.pkg, shapes))...)
	sort.Strings(uses)
	b.WriteString(strings.Join(uses, "") + "\n")
	for _, m := range mods {
		if path, ok := filePaths[m]; ok {
			fmt.Fprintf(&b, "#[path = %q]\n", path)
		}
		fmt.Fprintf(&b, "mod %s;\npub use %s::*;\n", m, m)
	}
	if tables != "" {
		fmt.Fprintf(&b, "#[path = %q]\npub mod __types%s;\n", TypeTablesFile, ModuleSuffix)
	}
	if len(traits) > 0 {
		fmt.Fprintf(&b, "pub mod %s {\n    pub use super::{%s as _};\n}\n", methodsModule, strings.Join(traits, " as _, "))
	}
	if startPackages != "" {
		fmt.Fprintf(&b, "#[path = %q]\nmod __start_packages%s;\n", StartPackagesFile, ModuleSuffix)
	}
	if runtimeAdapter != "" {
		fmt.Fprintf(&b, "#[path = %q]\nmod runtime_adapter;\n", runtimeAdapter)
	}
	if runtimeHook != "" {
		fmt.Fprintf(&b, "#[path = %q]\nmod runtime_hook;\n", runtimeHook)
	}
	// The package's unnamed struct types, each a Rust struct, and its
	// unnamed interface types with methods, each a newtype of Iface.
	for _, t := range shapes {
		b.WriteString("\n" + e.shapeDecl(t))
	}
	described, included := e.typeLinks()
	if links := sortedKeys(described[""]); len(links) > 0 {
		b.WriteString("\n// The package's unnamed types, which reflect finds by their strings\n// (gort::abi::typelinks).\ngort::type_links![\n    " + strings.Join(links, ",\n    ") + ",\n];\n")
	}
	if lists := sortedKeys(included[""]); len(lists) > 0 {
		b.WriteString("\ngort::type_lists![\n    " + strings.Join(lists, ",\n    ") + ",\n];\n")
	}
	b.WriteString("\n/// The package initializer: the imported packages', then the\n/// package's variables in Go's order, then its init functions.\n")
	b.WriteString("pub fn init() {\n    static DONE: std::sync::Once = std::sync::Once::new();\n    DONE.call_once(|| {\n")
	if runtimeAdapter != "" {
		b.WriteString("        runtime_adapter::install();\n")
	}
	for _, imp := range imports {
		fmt.Fprintf(&b, "        %s::init();\n", CrateName(imp))
	}
	if startPackages != "" {
		fmt.Fprintf(&b, "        __start_packages%s::start_packages();\n", ModuleSuffix)
	}
	for _, in := range inits {
		fmt.Fprintf(&b, "        %s();\n", e.initializerName(in))
	}
	for i := range e.initFuncs() {
		fmt.Fprintf(&b, "        init_%d_();\n", i+1)
	}
	if runtimeHook != "" {
		b.WriteString("        runtime_hook::install();\n")
	}
	b.WriteString("    });\n}\n")
	return crateHeader + e.prelude(b.String()) + b.String()
}

const StartPackagesFile = "start_packages.rs"

func StartPackages(paths []string) string {
	if len(paths) == 0 {
		return ""
	}
	var b strings.Builder
	b.WriteString(fileHeader + startPackagesFunction)
	for _, path := range paths {
		b.WriteString(startPackage(path))
	}
	b.WriteString("}\n")
	return b.String()
}

func StartTestedPackages(paths []string) string {
	var b strings.Builder
	b.WriteString(fileHeader + "use gort::prelude::*;\n\n" + startPackagesFunction)
	for _, path := range paths {
		b.WriteString(startPackage(path))
		if path == "testing" {
			fmt.Fprintf(&b, "    %s.store(GoString::lit(\"1\"));\n", calledByTests(path))
		}
	}
	b.WriteString("}\n")
	return b.String()
}

const startPackagesFunction = "pub fn start_packages() {\n"

func startPackage(path string) string { return fmt.Sprintf("    %s::init();\n", CrateName(path)) }

func ProgramEntry(goVersion string, godebug []string) string {
	return "\nfn main() {\n" + godebugSettings(goVersion, godebug) + "    gort::run_main(init, main_go)\n}\n"
}

func CalledByTestPrograms() map[string]string {
	return map[string]string{"internal/cpu": "Initialize", "testing": "testBinary"}
}

func calledByTests(path string) string { return CrateName(path) + "::" + CalledByTestPrograms()[path] }

func TestProgramEntry(goVersion string, godebug []string) string {
	cpu := fmt.Sprintf("            #[cfg(target_arch = \"x86_64\")]\n            %s(GoString::lit(\"\"));\n", calledByTests("internal/cpu"))
	return "\nfn main() {\n" + godebugSettings(goVersion, godebug) + "    gort::run_main(\n        || {\n" + cpu + "            init();\n        },\n        main_go,\n    )\n}\n"
}

func godebugSettings(goVersion string, godebug []string) string {
	if goVersion == "" {
		return ""
	}
	settings := "    gort::godebug::defaults_of_go(" + rustStrLit(goVersion) + ")"
	for _, setting := range godebug {
		settings += ".with(" + rustStrLit(setting) + ")"
	}
	return settings + ";\n"
}

func (e *Emitter) initializerName(in *types.Initializer) string {
	if n := in.Lhs[0].Name(); n != "_" {
		return "init_" + strings.TrimPrefix(ident(n), "r#") + "_"
	}
	for i, x := range e.facts.Types.InitOrder {
		if x == in {
			return fmt.Sprintf("init_%d_blank_", i)
		}
	}
	panic("rules: an initializer not in its package's order")
}

// initializer assigns package variables their initial values.
func (e *Emitter) initializer(in *types.Initializer) string {
	if len(in.Lhs) == 1 {
		v := in.Lhs[0]
		if v.Name() == "_" {
			if e.readsThroughAPointer(in.Rhs) {
				return e.discard(in.Rhs)
			}
			return "let _ = " + e.convert(in.Rhs, v.Type()) + ";\n"
		}
		return e.writeVar(v, e.given(in.Rhs, v.Type())) + ";\n"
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
