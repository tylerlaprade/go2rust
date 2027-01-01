package plain

import (
	"fmt"
	"go/ast"
	"go/constant"
	"go/token"
	"go/types"
	"maps"
	"slices"
	"strings"

	"golang.org/x/tools/go/packages"

	"go2rust/facts"
	"go2rust/order"
	"go2rust/rules"
)

type Translation struct {
	Files     []File
	Helpers   map[string]string
	Overflows bool
	Panics    bool
	Random    bool
	GoInput   bool
	GoNotice  bool
	LeftOut   []Refusal
	Refusals  []Refusal
}

func Emit(pkgs ...*packages.Package) Translation {
	judges := make([]*judge, len(pkgs))
	out := emit(pkgs, judges)
	if len(out.Refusals) > 0 {
		for _, j := range judges {
			for _, restore := range slices.Backward(j.restores) {
				restore()
			}
		}
	}
	return out
}

func emit(pkgs []*packages.Package, judges []*judge) Translation {
	local := map[string]string{}
	var names []string
	var reasons []Refusal
	for _, p := range pkgs {
		name := identifier(snakeCase(p.Name))
		if p.Name == "main" {
			name = "main"
		}
		local[p.PkgPath] = name
		names = append(names, name)
	}
	underscores := map[types.Object]int{}
	for i, p := range pkgs {
		judges[i] = openProgram(p, local, underscores)
	}
	planBoxes(judges)
	for i, p := range pkgs {
		j := judges[i]
		j.inspect()
		if len(p.Syntax) > 0 {
			name := names[i]
			if slices.Contains(names[:i], name) {
				j.no(p.Syntax[0], "another package has the same module name "+name)
			}
			if name != "main" && slices.Contains(written, name) {
				j.no(p.Syntax[0], "Rust already uses the module name "+name)
			}
		}
	}
	forbidScanComparisons(judges)
	forbidReadersBesideScans(judges)
	logPrefix := planLog(judges)
	starts := planStarts(judges)
	for _, j := range judges {
		reasons = append(reasons, j.whys...)
	}
	if len(pkgs) > 0 && !slices.Contains(names, "main") {
		reasons = append(reasons, Refusal{Reason: "the packages have no main program"})
	}
	if len(reasons) > 0 {
		return Translation{Refusals: inOrder(reasons)}
	}
	visible := map[types.Object]bool{}
	for _, pkg := range pkgs {
		for id, obj := range pkg.TypesInfo.Uses {
			for _, j := range judges {
				if j.Types != pkg.Types && (j.pathFunctions[obj] != notPath || packageVariable(obj) && j.pathValues[obj] != notPath) {
					reasons = append(reasons, Refusal{pkg.Fset.PositionFor(id.Pos(), false), "it uses a path from another package"})
				}
			}
			if obj.Pkg() != nil && obj.Pkg() != pkg.Types && local[obj.Pkg().Path()] != "" {
				visible[obj] = true
			}
		}
		for expr, tv := range pkg.TypesInfo.Types {
			if tv.Type == nil || tv.IsType() {
				continue
			}
			for named := range namedTypes(tv.Type) {
				if named.Obj().Pkg() == nil || named.Obj().Pkg() == pkg.Types || local[named.Obj().Pkg().Path()] == "" {
					continue
				}
				visible[named.Obj()] = true
				if _, ok := expr.(*ast.CompositeLit); ok && isStruct(pointee(tv.Type)) {
					if record, ok := named.Underlying().(*types.Struct); ok {
						for field := range record.Fields() {
							visible[field] = true
						}
					}
				}
			}
		}
	}
	if len(reasons) > 0 {
		return Translation{Refusals: inOrder(reasons)}
	}
	for _, v := range starts.first {
		if v.Pkg().Name() != "main" {
			visible[v] = true
			for named := range namedTypes(v.Type()) {
				visible[named.Obj()] = true
			}
		}
	}
	plan := planLooks(judges)
	var files []File
	var leftOut []Refusal
	helpers := map[string]string{}
	var random, goInput, notice bool
	durations := durationsAreRusts(judges)
	for i, j := range judges {
		p := j.Package
		order.Package(p.TypesInfo, p.Types, p.Syntax, j.standardError())
		j.followMovedBytes()
		e := writer{judge: j, looks: plan, startUp: starts, logPrefix: logPrefix, leaves: map[*ast.ReturnStmt]string{}, durations: durations, visible: visible, Facts: facts.Compute(p.TypesInfo, p.Syntax), helpers: map[string]string{}, libraries: map[string]bool{}, borrows: map[types.Object]borrow{}, sets: map[types.Object]bool{}, lines: map[types.Object]string{}, ownedBytes: map[types.Object]bool{}}
		for v := range plan.lent {
			e.borrows[v] = e.lentAs(v)
		}
		for _, other := range judges {
			for _, name := range other.Types.Scope().Names() {
				if v := other.Types.Scope().Lookup(name); packageVariable(v) && plainText(v.Type()) && !starts.worked[v] {
					e.borrows[v] = textLiteral
				}
			}
		}
		e.proveResults()
		e.countParameters()
		e.planSets()
		e.planCharacters()
		e.constants = map[*types.Const]bool{}
		e.declared = map[*types.Const]string{}
		e.early = map[ast.Expr]string{}
		start := len(files)
		taken := e.itemNames()
		for k, f := range p.Syntax {
			var b strings.Builder
			file := File{Module: names[i], Main: p.Name == "main" && k == 0, start: rules.PackageMark(f.Package), Package: p, Source: f, taken: taken}
			if k == 0 {
				file.header = fileStart
			}
			if file.Main {
				for _, name := range names {
					if name != "main" {
						file.mods = append(file.mods, name)
					}
				}
			}
			for i, d := range f.Decls {
				b.WriteString(e.opensMethods(f.Decls, i) + e.declaration(d) + e.closesMethods(f.Decls, i))
				if i+1 < len(f.Decls) && !(e.constantGroup(d) && e.constantGroup(f.Decls[i+1]) && e.line(d.End())+1 == e.line(f.Decls[i+1].Pos())) {
					b.WriteString("\n")
				}
			}
			file.Rust = e.withoutStars(b.String())
			files = append(files, file)
		}
		e.finishConstants(files[start:])
		random = random || e.random
		goInput = goInput || e.goInput
		e.finishSlices()
		e.modules(&files[start], names, helpers)
		notice = notice || e.methods.growth
		reasons = append(reasons, j.whys...)
		leftOut = append(leftOut, j.leftOut...)
	}
	if len(reasons) > 0 {
		return Translation{Refusals: inOrder(reasons)}
	}
	overflows := finish(files)
	for _, f := range files {
		for _, name := range f.confused {
			reasons = append(reasons, Refusal{Reason: "Rust would read its own name " + name + " as the program's"})
		}
	}
	if len(reasons) > 0 {
		return Translation{Refusals: inOrder(reasons)}
	}
	return Translation{Files: files, Helpers: helpers, Overflows: overflows, Panics: slices.ContainsFunc(pkgs, dividesOrIndexes), Random: random, GoInput: goInput, GoNotice: notice, LeftOut: inOrder(leftOut)}
}

func (e *writer) modules(first *File, names []string, helpers map[string]string) {
	var imports []string
	switch {
	case e.maps && len(e.sets) > 0:
		imports = append(imports, "use std::collections::{HashMap, HashSet};")
	case len(e.sets) > 0:
		imports = append(imports, "use std::collections::HashSet;")
	case e.maps:
		imports = append(imports, "use std::collections::HashMap;")
	}
	if e.late {
		imports = append(imports, "use std::sync::LazyLock;")
	}
	if e.sleeps {
		imports = append(imports, "use std::thread::sleep;")
	}
	switch {
	case e.waits && e.clock:
		imports = append(imports, "use std::time::{Duration, UNIX_EPOCH};")
	case e.waits:
		imports = append(imports, "use std::time::Duration;")
	case e.clock:
		imports = append(imports, "use std::time::UNIX_EPOCH;")
	}
	for _, key := range []string{"error", "write", "os_string", "path", "cells"} {
		if use := e.helpers[key]; use != "" {
			imports = append(imports, use)
			delete(e.helpers, key)
		}
	}
	if len(e.helpers) > 0 {
		name := "helpers"
		for slices.Contains(names, name) || e.Package.Types.Scope().Lookup(name) != nil {
			name += "_"
		}
		path := name + ".rs"
		if !first.Main {
			path = first.Module + "/" + path
		}
		var body strings.Builder
		if e.helpers["entries"] != "" {
			body.WriteString("use std::collections::HashMap;\n")
		}
		if e.helpers["slice"] != "" {
			body.WriteString(cellImports + "\n")
		}
		for _, key := range slices.Sorted(maps.Keys(e.helpers)) {
			body.WriteString("\n" + strings.TrimSpace(e.helpers[key]) + "\n")
		}
		helpers[path] = body.String()
		first.helperModule = name
		for key := range e.helpers {
			switch key {
			case "failure":
				first.helperItems = append(first.helperItems, "Failure")
			case "LineReader":
				first.helperItems = append(first.helperItems, key)
			case "slice":
				first.helperItems = append(first.helperItems, sliceName, "Element")
			default:
				if strings.HasPrefix(strings.TrimSpace(e.helpers[key]), "pub(super) fn ") {
					first.helperItems = append(first.helperItems, key)
				}
			}
		}
		slices.Sort(first.helperItems)

	}
	first.imports = nil
	for _, name := range slices.Sorted(maps.Keys(e.libraries)) {
		first.imports = append(first.imports, "use std::"+name+";")
	}
	for _, use := range imports {
		if use = first.importOf(use); use != "" {
			first.imports = append(first.imports, use)
		}
	}
}

func finish(files []File) bool {
	p := &program{}
	ends := make([]string, len(files))
	for i, f := range files {
		list, end := parse(f.Rust)
		p.files = append(p.files, settled(tidied(withoutSpareLabels(withoutLabeledBodies(list)))))
		ends[i] = end
	}
	for i, f := range files {
		if f.helperModule != "" {
			var used []string
			for _, key := range f.helperItems {
				for k, source := range files {
					if source.Package == f.Package && !f.taken[key] && names(p.files[k], key) {
						used = append(used, key)
						break
					}
				}
			}
			f.mods = append(f.mods, f.helperModule)
			if len(used) > 0 {
				f.imports = append(f.imports, "use "+f.helperModule+"::{"+strings.Join(used, ", ")+"};")
			}
		}
		var head strings.Builder
		for _, name := range f.mods {
			head.WriteString("mod " + name + ";\n")
		}
		head.WriteString("\n" + strings.Join(f.imports, "\n") + "\n\n")
		top, end := parse(head.String())
		if len(p.files[i]) > 0 {
			p.files[i][0].space = end + p.files[i][0].space
		}
		p.files[i] = append(top, p.files[i]...)
	}
	var attributes string
	if p.matchesOnNames() {
		attributes = "#![deny(unreachable_patterns)]\n\n"
	}
	for i := range files {
		files[i].writePaths(p.files[i])
		f := files[i]
		var b strings.Builder
		write(&b, p.files[i])
		files[i].Rust = f.start + unmarked(b.String()) + ends[i]
		if f.Main {
			f.header += attributes
		}
		files[i].Rust = f.header + files[i].Rust
	}
	return p.calculates()
}

type writer struct {
	looks
	logPrefix  string
	leaves     map[*ast.ReturnStmt]string
	dimensions map[types.Object]bool
	counting
	visible map[types.Object]bool
	methods sliceMethods
	results results
	*judge
	*facts.Facts
	fn            *facts.Func
	next          int
	maps          bool
	sets          map[types.Object]bool
	random        bool
	durations     bool
	waits         bool
	sleeps        bool
	late          bool
	startUp       startPlan
	clock         bool
	characters    map[types.Object]bool
	goInput       bool
	constants     map[*types.Const]bool
	declared      map[*types.Const]string
	constantDecls []constantDecl
	early         map[ast.Expr]string
	helpers       map[string]string
	libraries     map[string]bool
	borrows       map[types.Object]borrow
	lines         map[types.Object]string
	ownedBytes    map[types.Object]bool
}

func (e *writer) temp(prefix string) string {
	for {
		e.next++
		name := fmt.Sprintf("%s%d", prefix, e.next)
		if !e.taken(name) {
			return name
		}
	}
}

func (e *writer) taken(name string) bool {
	if e.fn == nil {
		return false
	}
	for used := range e.fn.Names {
		if snakeCase(used) == name || used == name {
			return true
		}
	}
	return false
}

func tuple(parts []string) string {
	if len(parts) == 1 {
		return parts[0]
	}
	return "(" + strings.Join(parts, ", ") + ")"
}

func (e *writer) name(obj types.Object) string {
	if obj == nil {
		return "_"
	}
	if e.fn != nil && obj == e.fn.Sig.Recv() {
		return "self"
	}
	if obj.Name() == "main" && obj.Parent() == e.Package.Types.Scope() {
		return "main"
	}
	if pkg := obj.Pkg(); pkg != nil && pkg != e.Package.Types && obj.Parent() == pkg.Scope() && e.local[pkg.Path()] != "" {
		path := e.local[pkg.Path()] + "::" + e.rustName(obj)
		if e.Package.Name == "main" {
			return path
		}
		return "crate::" + path
	}
	return e.rustName(obj)
}

func (e *writer) library(module string) string {
	for _, name := range e.local {
		if name == module {
			return "std::" + module
		}
	}
	e.libraries[module] = true
	return module
}

func (e *writer) rust(t types.Type) string {
	if duration(t) {
		if e.durations {
			e.waits = true
			return "Duration"
		}
		return "i64"
	}
	if alias, ok := t.(*types.Alias); ok && alias.Obj().Pkg() == e.Package.Types {
		return e.name(alias.Obj())
	}
	if failure(t) {
		return e.failureType()
	}
	switch v := types.Unalias(t).(type) {
	case *types.Pointer:
		if e.record(v.Elem()) {
			return "Rc<" + e.rust(v.Elem()) + ">"
		}
		if e.elementPointers {
			return "Element"
		}
		return "Rc<Cell<isize>>"
	case *types.Named:
		return e.name(v.Obj())
	case *types.Basic:
		if v.Info()&types.IsString != 0 {
			return "String"
		}
		return rules.BasicType(v)
	case *types.Array:
		return fmt.Sprintf("[%s; %d]", e.rust(v.Elem()), v.Len())
	case *types.Slice:
		return "Vec<" + e.rust(v.Elem()) + ">"
	case *types.Map:
		e.maps = true
		return "HashMap<" + e.rust(v.Key()) + ", " + e.rust(v.Elem()) + ">"
	}
	panic(fmt.Sprintf("plain: unchecked type %s", t))
}

func (e *writer) clone(t types.Type) bool { return e.record(t) || needsClone(t) }
func needsClone(t types.Type) bool {
	switch v := t.Underlying().(type) {
	case *types.Basic:
		return v.Info()&types.IsString != 0
	case *types.Array:
		return needsClone(v.Elem())
	case *types.Struct:
		for f := range v.Fields() {
			if needsClone(f.Type()) {
				return true
			}
		}
		return false
	}
	return true
}

func (e *writer) zero(t types.Type) string {
	if failure(t) {
		return "None"
	}
	if e.durations && duration(t) {
		return e.wait(0)
	}
	switch v := t.Underlying().(type) {
	case *types.Basic:
		switch {
		case v.Info()&types.IsString != 0:
			return "String::new()"
		case v.Info()&types.IsBoolean != 0:
			return "false"
		case v.Info()&types.IsFloat != 0:
			return "0.0"
		default:
			return "0"
		}
	case *types.Slice:
		return "Vec::new()"
	case *types.Array:
		if !needsClone(t) && long(t) {
			return fmt.Sprintf("[%s; %d]", e.zero(v.Elem()), v.Len())
		}
	}
	return "Default::default()"
}

func literal(v constant.Value, t types.Type) string {
	b := t.Underlying().(*types.Basic)
	switch {
	case b.Info()&types.IsString != 0:
		return rules.TextLiteral(constant.StringVal(v))
	case b.Info()&types.IsBoolean != 0:
		return v.ExactString()
	case b.Info()&types.IsInteger != 0:
		return rules.IntLit(v, b)
	case b.Info()&types.IsFloat != 0:
		return rules.FloatLit(v, b)
	}
	panic(fmt.Sprintf("plain: unchecked literal %s", v))
}

func (e *writer) visibility(obj types.Object) string {
	if e.visible[obj] {
		return "pub "
	}
	return ""
}

func (e *writer) declaration(decl ast.Decl) string {
	var out strings.Builder
	switch d := decl.(type) {
	case *ast.FuncDecl:
		e.fn = e.Funcs[d]
		e.countLoops(d.Body)
		e.next = 0
		out.WriteString(rules.DocMark(d.Pos()) + e.function(d) + rules.TrailingMark(d.Pos(), d.End()) + "\n")
		e.fn = nil
	case *ast.GenDecl:
		if d.Tok == token.IMPORT {
			return ""
		}
		for _, s := range d.Specs {
			out.WriteString(rules.DocMark(s.Pos()))
			switch v := s.(type) {
			case *ast.TypeSpec:
				obj := e.TypesInfo.Defs[v.Name].(*types.TypeName)
				prefix := e.visibility(obj)
				if e.fn != nil {
					prefix = ""
				}
				t := obj.Type()
				name := e.name(obj)
				if rec, ok := t.Underlying().(*types.Struct); ok && !obj.IsAlias() {
					if e.record(t) {
						out.WriteString(e.recordDefinition(name, prefix, rec))
						break
					}
					derives := "Clone, Default, PartialEq"
					if e.fieldReadsOnly(t) {
						derives = "Default"
					} else if !needsClone(t) {
						derives = "Clone, Copy, Default, PartialEq"
					}
					fmt.Fprintf(&out, "#[derive(%s)]\n%sstruct %s {\n", derives, prefix, name)
					for f := range rec.Fields() {
						access := e.visibility(f)
						if e.fn != nil {
							access = ""
						}
						fmt.Fprintf(&out, "%s%s: %s,\n", access, e.name(f), e.rust(f.Type()))
					}
					out.WriteString("}\n")
				} else {
					underlying := t.Underlying()
					if obj.IsAlias() {
						underlying = types.Unalias(t)
					}
					fmt.Fprintf(&out, "%stype %s = %s;\n", prefix, name, e.rust(underlying))
				}
			case *ast.ValueSpec:
				if e.fn == nil && e.sentinel(v) {
					arg := v.Values[0].(*ast.CallExpr).Args[0]
					out.WriteString(e.visibility(e.TypesInfo.Defs[v.Names[0]]) + e.sentinelFunc(e.name(e.TypesInfo.Defs[v.Names[0]]), constant.StringVal(e.TypesInfo.Types[arg].Value)))
				} else if d.Tok == token.VAR && e.fn == nil {
					out.WriteString(e.staticItems(v))
				} else if d.Tok == token.VAR {
					out.WriteString(e.bind(identsOf(v.Names), v.Values))
				} else {
					e.constantDecls = append(e.constantDecls, constantDecl{v, e.fn != nil})
				}
			}
			out.WriteString(rules.TrailingMark(s.Pos(), s.End()))
			if e.fn == nil && d.Tok == token.TYPE {
				out.WriteString("\n")
			}
		}
	}
	return out.String()
}

func (e *writer) constantGroup(d ast.Decl) bool {
	group, ok := d.(*ast.GenDecl)
	return ok && group.Tok == token.CONST
}

func (e *writer) line(p token.Pos) int {
	return e.Fset.Position(p).Line
}

func representable(c *types.Const) bool {
	if c.Type() == types.Typ[types.UntypedInt] {
		_, ok := constant.Int64Val(c.Val())
		return ok
	}
	return true
}

func (e *writer) receiver(list []ast.Decl, i int) types.Type {
	if i < 0 || i == len(list) {
		return nil
	}
	d, ok := list[i].(*ast.FuncDecl)
	if !ok || d.Recv == nil {
		return nil
	}
	return e.Funcs[d].Sig.Recv().Type()
}

func (e *writer) opensMethods(list []ast.Decl, i int) string {
	t := e.receiver(list, i)
	if t == nil || types.Identical(t, e.receiver(list, i-1)) {
		return ""
	}
	start, doc := list[i].Pos(), list[i].(*ast.FuncDecl).Doc
	if doc != nil {
		start = doc.Pos()
	}
	return rules.CommentMark(start) + "impl " + e.rust(t) + " {\n"
}

func (e *writer) closesMethods(list []ast.Decl, i int) string {
	t := e.receiver(list, i)
	if t == nil || types.Identical(t, e.receiver(list, i+1)) {
		return ""
	}
	return "}\n"
}

func (e *writer) function(d *ast.FuncDecl) string {
	sig := e.fn.Sig
	var args, results, locals []string
	prefix := e.visibility(e.TypesInfo.Defs[d.Name])
	if sig.Recv() != nil {
		if e.lent[sig.Recv()] {
			args = append(args, "&self")
		} else {
			args = append(args, "mut self")
		}
	}
	for v := range sig.Params().Variables() {
		if e.groups[v] {
			continue
		}
		name := e.name(v)
		if name == "_" || name == "" {
			name = "_"
		} else {
			name = "mut " + name
		}
		typ := e.rust(v.Type())
		if e.byteText[v] {
			typ = "&[u8]"
		} else if e.lent[v] {
			typ = e.lentType(v)
		} else if e.dimensions[v] {
			typ = "usize"
		} else if list := borrowedList(v.Type()); list != nil {
			typ = "&[" + e.rust(list.Elem()) + "]"
		} else if _, ok := types.Unalias(v.Type()).(*types.Map); ok {
			typ = "&" + typ
		}
		args = append(args, name+": "+typ)
	}
	boxed := e.boxes.functions[e.TypesInfo.Defs[d.Name].(*types.Func)]
	for v := range sig.Results().Variables() {
		if e.fixed[e.TypesInfo.Defs[d.Name].(*types.Func)] {
			results = append(results, "&'static str")
		} else if e.pathFunctions[e.TypesInfo.Defs[d.Name]] != notPath {
			results = append(results, e.pathType(e.pathFunctions[e.TypesInfo.Defs[d.Name]]))
		} else if boxed && failure(v.Type()) {
			continue
		} else {
			results = append(results, e.rust(v.Type()))
		}
		if v.Name() != "" && v.Name() != "_" {
			locals = append(locals, "let mut "+e.name(v)+": "+e.rust(v.Type())+" = "+e.zero(v.Type())+";\n")
		}
	}
	head := prefix + "fn " + e.name(e.TypesInfo.Defs[d.Name]) + "(" + strings.Join(args, ", ") + ")"
	if boxed {
		head += " -> " + e.boxedType(results)
	} else if e.results.functions[sig] {
		head += " -> Result<" + results[0] + ", Failure>"
	} else if len(results) > 0 {
		head += " -> " + tuple(results)
	}
	body := strings.Join(locals, "") + e.body(d.Body)
	if e.name(e.TypesInfo.Defs[d.Name]) == "main" && sig.Recv() == nil {
		body = e.startFirst() + body
	}
	return head + " {\n" + body + "}\n"
}

type File struct {
	Module, Rust string
	helperModule string
	helperItems  []string
	taken        map[string]bool
	confused     []string
	header       string
	start        string
	mods         []string
	imports      []string
	Package      *packages.Package
	Source       *ast.File
	Comments     map[token.Pos][]*ast.CommentGroup
	Main         bool
}

const fileStart = rules.FileHeader

func names(list []*node, name string) bool {
	for i, n := range list {
		if n.text == name && !namesAModule(list, i) || names(n.kids, name) {
			return true
		}
	}
	return false
}

var (
	written      = strings.Fields("self Self super std io str bool true false i8 i16 i32 i64 isize u8 u16 u32 u64 usize f32 f64 v c i main main_go fastrand go_input")
	closureNames = strings.Fields("v c i")
)
