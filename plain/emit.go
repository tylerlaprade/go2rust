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
	"go2rust/rules"
)

type Translation struct {
	Files        []File
	Helpers      map[string]string
	Overflows    bool
	Panics       bool
	Random       bool
	GoInput      bool
	LocalTime    bool
	SecureRandom bool
	GoNotice     bool
	LeftOut      []Refusal
	Refusals     []Refusal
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
	for _, p := range pkgs {
		name := identifier(snakeCase(p.Name))
		if p.Name == "main" {
			name = "main"
		}
		local[p.PkgPath] = name
		names = append(names, name)
	}
	g := judging{pkgs: pkgs, judges: judges, names: names, local: local, underscores: map[types.Object]int{}}
	plans, reasons := g.settle()
	if len(reasons) > 0 {
		return Translation{Refusals: reasons}
	}
	visible, made := map[types.Object]bool{}, map[types.Object]bool{}
	for _, pkg := range pkgs {
		for _, obj := range pkg.TypesInfo.Uses {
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
				if _, ok := expr.(*ast.CompositeLit); ok && types.Unalias(pointsTo(tv.Type)) == named {
					if record, ok := named.Underlying().(*types.Struct); ok {
						for field := range record.Fields() {
							visible[field], made[field] = true, true
						}
					}
				}
			}
		}
	}
	for _, v := range plans.starts.first {
		if v.Pkg().Name() != "main" {
			visible[v] = true
			for named := range namedTypes(v.Type()) {
				visible[named.Obj()] = true
			}
		}
	}
	for _, j := range judges {
		j.showErrors(visible)
	}
	judges[0].reader.lendValues(judges)
	var files []File
	var leftOut []Refusal
	helpers := map[string]string{}
	var random, secureRandom, goInput, localTime, notice bool
	durations := durationsAreRusts(judges)
	for _, j := range judges {
		j.readCells()
	}
	onlyRead := onlyReadOutside(judges, made)
	for i, j := range judges {
		p := j.Package
		e := writer{judge: j, ordered: plans.ordered, startUp: plans.starts, logPlan: plans.logPlan, leaves: map[*ast.ReturnStmt]string{}, durations: durations, visible: visible, onlyRead: onlyRead, Facts: facts.Compute(p.TypesInfo, p.Syntax), helpers: map[string]string{}, libraries: map[string]bool{}, shares: map[string]bool{}, borrows: map[types.Object]borrow{}, early: map[ast.Expr]rustExpr{}, lockNames: map[*lockTaken]string{}, sets: map[types.Object]bool{}, lines: map[types.Object]string{}, ownedBytes: map[types.Object]bool{}, bytesOnlyRead: map[*ast.CallExpr]bool{}}
		for v := range j.lent {
			e.borrows[v] = e.lentAs(v)
		}
		for _, other := range judges {
			for _, name := range other.Types.Scope().Names() {
				if v := other.Types.Scope().Lookup(name); packageVariable(v) && plainText(v.Type()) && !plans.starts.worked[v] {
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
		start := len(files)
		taken := map[string]bool{}
		for k, f := range p.Syntax {
			var b strings.Builder
			file := File{Module: spelling(names[i]), Main: p.Name == "main" && k == 0, start: rules.PackageMark(f.Package), Package: p, Source: f, taken: taken}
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
			file.Rust = b.String()
			files = append(files, file)
		}
		e.finishConstants(files[start:])
		random = random || e.random
		secureRandom = secureRandom || e.secureRandom
		goInput = goInput || e.goInput
		localTime = localTime || e.localTime
		e.finishSlices()
		e.modules(&files[start], names, helpers)
		notice = notice || e.methods.growth || e.helpers["random_f32"] != ""
		reasons = append(reasons, j.whys...)
		leftOut = append(leftOut, j.leftOut...)
	}
	if len(reasons) > 0 {
		return Translation{Refusals: inOrder(reasons)}
	}
	finish(files)
	for _, f := range files {
		for _, name := range f.confused {
			reasons = append(reasons, Refusal{Reason: "Rust would read its own name " + name + " as the program's"})
		}
	}
	if len(reasons) > 0 {
		return Translation{Refusals: inOrder(reasons)}
	}
	return Translation{Files: files, Helpers: helpers, Overflows: slices.ContainsFunc(pkgs, calculates), Panics: slices.ContainsFunc(pkgs, dividesOrIndexes), Random: random, SecureRandom: secureRandom, GoInput: goInput, LocalTime: localTime, GoNotice: notice, LeftOut: inOrder(leftOut)}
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
			if key == "cells" {
				delete(e.shares, "Cell")
				delete(e.shares, "Rc")
			}
		}
	}
	imports = append(imports, e.sharingImports()...)
	if e.helpers["message"] != "" && e.namesFilesByText() {
		e.helpers["message"] = errorMessageOfText
	}
	e.finishNetwork()
	if len(e.helpers) > 0 {
		name := "helpers"
		for slices.Contains(names, name) {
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
			case "LineReader", "Network":
				first.helperItems = append(first.helperItems, key)
			case "slice":
				first.helperItems = append(first.helperItems, sliceName, "Element")
			default:
				if strings.HasPrefix(strings.TrimPrefix(strings.TrimSpace(e.helpers[key]), "#[cfg(unix)]\n"), "pub(super) fn ") {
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
	first.imports = append(first.imports, imports...)
}

func finish(files []File) {
	items := make([][]*node, len(files))
	ends := make([]string, len(files))
	for i, f := range files {
		list, end := parse(f.Rust)
		items[i] = list
		f.collectNames(list)
		ends[i] = end
	}
	for i, f := range files {
		if f.helperModule != "" {
			var used []string
			for _, key := range f.helperItems {
				for k, source := range files {
					if source.Package == f.Package && !f.taken[key] && names(items[k], key) {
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
		head.WriteString("\n")
		for _, use := range f.imports {
			if use = f.importOf(use); use != "" {
				head.WriteString(use + "\n")
			}
		}
		head.WriteString("\n")
		if i > 0 && files[i].Package == files[i-1].Package {
			files[i].helperModule, files[i].helperItems = files[i-1].helperModule, files[i-1].helperItems
		}
		files[i].writePaths(items[i])
		write(&head, items[i])
		files[i].Rust = f.header + f.start + unmarked(head.String()) + ends[i]
	}
}

type writer struct {
	changedBindings map[types.Object]bool
	leading         leading
	logPlan         logPlan
	leaves          map[*ast.ReturnStmt]string
	dimensions      map[types.Object]bool
	counting
	visible  map[types.Object]bool
	onlyRead map[*types.Var]bool
	methods  sliceMethods
	results  results
	*judge
	*facts.Facts
	fn            *facts.Func
	scope         string
	ordered       map[types.Object]string
	maps          bool
	sets          map[types.Object]bool
	random        bool
	secureRandom  bool
	durations     bool
	waits         bool
	sleeps        bool
	late          bool
	startUp       startPlan
	clock         bool
	characters    map[types.Object]bool
	goInput       bool
	localTime     bool
	constants     map[*types.Const]bool
	declared      map[*types.Const]string
	constantDecls []constantDecl
	helpers       map[string]string
	libraries     map[string]bool
	shares        map[string]bool
	borrows       map[types.Object]borrow
	early         map[ast.Expr]rustExpr
	lockNames     map[*lockTaken]string
	lines         map[types.Object]string
	ownedBytes    map[types.Object]bool
	bytesOnlyRead map[*ast.CallExpr]bool
}

func tuple(parts []string) string {
	if len(parts) == 1 {
		return parts[0]
	}
	return "(" + strings.Join(parts, ", ") + ")"
}

func (e *writer) name(obj types.Object) string {
	if name := e.ordered[obj]; name != "" {
		return name
	}
	if obj == nil {
		return "_"
	}
	if v, ok := obj.(*types.Var); ok && v == nil {
		panic("the writer asks for the name of a variable that doesn't exist")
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
	if network(t) {
		e.helpers["Network"] = networkType
		return "Network"
	}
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
		if e.lentPointer(v) {
			return e.rust(v.Elem())
		}
		if e.sharedPointer(v) {
			e.uses("Rc")
			return "Rc<" + e.rust(v.Elem()) + ">"
		}
		if e.record(v.Elem()) {
			return "Rc<" + e.rust(v.Elem()) + ">"
		}
		if e.elementPointers {
			return "Element"
		}
		return "Rc<Cell<isize>>"
	case *types.TypeParam:
		return e.name(v.Obj())
	case *types.Named:
		if v.TypeArgs().Len() == 0 {
			return e.name(v.Obj()) + e.letters(v.TypeParams())
		}
		return e.name(v.Obj()) + e.filledIn(v.TypeArgs())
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

func (e *writer) clone(t types.Type) bool { return e.record(t) || e.needsClone(t) }

func (j *judge) needsClone(t types.Type) bool {
	if j.copies(t) || network(t) {
		return false
	}
	switch v := declaredType(t).Underlying().(type) {
	case *types.Basic:
		return v.Info()&types.IsString != 0
	case *types.Array:
		return j.needsClone(v.Elem())
	case *types.Struct:
		if j.locks.lockOf(t) != nil {
			return true
		}
		for f := range v.Fields() {
			if j.cells[f.Origin()] || j.needsClone(f.Type()) {
				return true
			}
		}
		return false
	}
	return true
}

func (e *writer) zero(t types.Type) string {
	if failure(t) || e.sharedPointer(t) {
		return "None"
	}
	if namedRows(t) {
		return e.rust(t) + "(Vec::new())"
	}
	if e.textOf(t) != nil {
		return "Default::default()"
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
		if !e.needsClone(t) && long(t) {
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
		if constant.Sign(v) < 0 {
			return constant.ToInt(v).ExactString() + rules.BasicType(b)
		}
		return rules.IntLit(v, b)
	case b.Info()&types.IsFloat != 0:
		return rules.FloatLit(v, b)
	}
	panic(fmt.Sprintf("plain: unchecked literal %s", v))
}

func bareNumber(v constant.Value, t types.Type) string {
	if is(t, types.IsInteger) {
		return constant.ToInt(v).ExactString()
	}
	text := strings.TrimSuffix(strings.TrimPrefix(literal(v, t), "("), ")")
	return strings.TrimSuffix(strings.TrimSuffix(text, "f64"), "f32")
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
		e.reserveNames(d)
		e.countLoops(d.Body)
		e.planBindings(d.Body)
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
					out.WriteString(e.sharedDefinition(name, prefix, t))
				} else if namedRows(t) {
					fmt.Fprintf(&out, "#[derive(Clone)]\n%sstruct %s(%s%s);\n", prefix, name, prefix, e.rust(t.Underlying()))
					out.WriteString(e.rowsDisplay(t))
				} else if text := e.textOf(t); text != nil && !obj.IsAlias() {
					out.WriteString(e.textDeclaration(name, prefix, text))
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
				} else if d.Tok == token.VAR && e.fn != nil && e.nobodyReads(v) {
					continue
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

func (e *writer) methodsOf(list []ast.Decl, i int) string {
	if i < 0 || i == len(list) {
		return ""
	}
	d, ok := list[i].(*ast.FuncDecl)
	if !ok || d.Recv == nil {
		return ""
	}
	sig := e.Funcs[d].Sig
	owner := sig.Recv().Type()
	if p, ok := owner.(*types.Pointer); ok && e.sharedPointer(p) {
		owner = p.Elem()
	}
	return "impl" + e.bounds(sig.RecvTypeParams()) + " " + e.rust(owner) + " {\n"
}

func (e *writer) opensMethods(list []ast.Decl, i int) string {
	opening := e.methodsOf(list, i)
	if opening == "" || opening == e.methodsOf(list, i-1) {
		return ""
	}
	start, doc := list[i].Pos(), list[i].(*ast.FuncDecl).Doc
	if doc != nil {
		start = doc.Pos()
	}
	return rules.CommentMark(start) + opening
}

func (e *writer) closesMethods(list []ast.Decl, i int) string {
	opening := e.methodsOf(list, i)
	if opening == "" || opening == e.methodsOf(list, i+1) {
		return ""
	}
	return "}\n"
}

func readOnly(t types.Type, written string) string {
	if borrowedList(t) != nil {
		return "&[" + strings.TrimSuffix(strings.TrimPrefix(written, "Vec<"), ">") + "]"
	}
	return "&" + written
}

func (e *writer) function(d *ast.FuncDecl) string {
	sig := e.fn.Sig
	var args, results, locals []string
	prefix := e.visibility(e.TypesInfo.Defs[d.Name])
	if sig.Recv() != nil {
		args = append(args, e.receiver(sig.Recv()))
	}
	for v := range sig.Params().Variables() {
		if e.groups[v] {
			continue
		}
		name := e.name(v)
		typ := e.held(v)
		switch {
		case name == "_" || name == "":
			name = "_"
		case e.lentPointer(v.Type()) || e.lendsShared(v):
		default:
			name = e.changeable(v) + name
		}
		if e.lentPointer(v.Type()) {
			typ = e.reference(v) + typ
			if c := pointedCollection(v.Type()); c != nil && !e.mutable[v] {
				typ = readOnly(c, e.rust(c))
			}
		} else if e.lendsShared(v) {
			typ = "&" + e.rust(v.Type().(*types.Pointer).Elem())
			if e.mayBeNil(v) {
				typ = "Option<" + typ + ">"
			}
		}
		if e.byteText[v] {
			typ = "&[u8]"
		} else if e.lent[v] {
			typ = e.lentType(v)
		} else if e.dimensions[v] {
			typ = "usize"
		} else if list := borrowedList(v.Type()); list != nil {
			typ = readOnly(list, typ)
		} else if _, ok := types.Unalias(v.Type()).(*types.Map); ok {
			typ = readOnly(v.Type(), typ)
		}
		args = append(args, name+": "+typ)
	}
	boxed := e.boxes.functions[e.TypesInfo.Defs[d.Name].(*types.Func)]
	for v := range sig.Results().Variables() {
		if e.fixed[e.TypesInfo.Defs[d.Name].(*types.Func)] {
			results = append(results, "&'static str")
		} else if e.byteResults[v] {
			results = append(results, "Vec<u8>")
		} else if e.pathFunctions[e.TypesInfo.Defs[d.Name]] != notPath {
			results = append(results, e.pathType(e.pathFunctions[e.TypesInfo.Defs[d.Name]]))
		} else if boxed && failure(v.Type()) {
			continue
		} else {
			results = append(results, e.held(v))
		}
		if v.Name() != "" && v.Name() != "_" {
			locals = append(locals, "let "+e.changeable(v)+e.name(v)+": "+e.held(v)+" = "+e.zero(v.Type())+";\n")
		}
	}
	head := prefix + "fn " + e.name(e.TypesInfo.Defs[d.Name]) + e.bounds(sig.TypeParams()) + "(" + strings.Join(args, ", ") + ")"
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
