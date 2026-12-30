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
	Overflows bool
	Refusals  []Refusal
}

func Emit(p *packages.Package, modules []string) Translation {
	j := inspect(p)
	if len(j.whys) != 0 {
		return Translation{Refusals: j.whys}
	}
	order.Package(p.TypesInfo, p.Types, p.Syntax)
	e := writer{judge: j, Facts: facts.Compute(p.TypesInfo, p.Syntax), helpers: map[string]string{}, borrows: map[types.Object]borrow{}}
	e.proveResults()
	files := make([]File, len(p.Syntax))
	main := p.Types.Scope().Lookup("main").Pos()
	var imports strings.Builder
	for i, f := range p.Syntax {
		files[i] = File{Module: modules[i], Main: f.FileStart <= main && main < f.FileEnd}
		if !files[i].Main {
			fmt.Fprintf(&imports, "mod %s;\nuse %s::*;\n", modules[i], modules[i])
		}
	}
	for i, f := range p.Syntax {
		var b strings.Builder
		b.WriteString(fileStart)
		b.WriteString(rules.PackageMark(f.Package))
		if files[i].Main {
			b.WriteString(imports.String())
		} else {
			b.WriteString("use super::*;\n")
		}
		e.maps = false
		for _, d := range f.Decls {
			b.WriteString(e.declaration(d))
		}
		if e.maps {
			files[i].Rust = strings.Replace(b.String(), fileStart, fileStart+"use std::collections::HashMap;\n\n", 1)
			continue
		}
		files[i].Rust = b.String()
	}
	if len(j.whys) > 0 {
		return Translation{Refusals: j.whys}
	}
	overflows := finish(files)
	for i := range files {
		if files[i].Main {
			for _, key := range slices.Sorted(maps.Keys(e.helpers)) {
				files[i].Rust += "\n" + e.helpers[key] + "\n"
			}
		}
	}
	return Translation{Files: files, Overflows: overflows}
}

func finish(files []File) bool {
	p := &program{}
	ends := make([]string, len(files))
	for i, f := range files {
		list, end := parse(f.Rust)
		list = tidied(list)
		visible(list)
		list, vars := settled(list)
		p.files = append(p.files, list)
		p.variables = append(p.variables, vars...)
		ends[i] = end
	}
	for i, f := range files {
		var b strings.Builder
		write(&b, p.files[i])
		files[i].Rust = b.String() + ends[i]
		if f.Main {
			files[i].Rust = strings.Replace(files[i].Rust, fileStart, fileStart+allowed(p.named()), 1)
		}
	}
	return p.calculates()
}

type writer struct {
	results results
	*judge
	*facts.Facts
	fn      *facts.Func
	next    int
	maps    bool
	helpers map[string]string
	borrows map[types.Object]borrow
}

func (e *writer) temp(prefix string) string {
	for {
		e.next++
		name := fmt.Sprintf("%s%d", prefix, e.next)
		if !e.fn.Names[name] {
			return name
		}
	}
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
	return rules.Ident(obj.Name())
}

func (e *writer) rust(t types.Type) string {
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

func (e *writer) declaration(decl ast.Decl) string {
	var out strings.Builder
	switch d := decl.(type) {
	case *ast.FuncDecl:
		e.fn = e.Funcs[d]
		e.next = 0
		out.WriteString(rules.DocMark(d.Pos()) + e.function(d) + rules.TrailingMark(d.Pos(), d.End()) + "\n")
		e.fn = nil
	case *ast.GenDecl:
		if d.Tok == token.IMPORT {
			return ""
		}
		prefix := "pub "
		if e.fn != nil {
			prefix = ""
		}
		for _, s := range d.Specs {
			out.WriteString(rules.DocMark(s.Pos()))
			switch v := s.(type) {
			case *ast.TypeSpec:
				obj := e.TypesInfo.Defs[v.Name].(*types.TypeName)
				t := obj.Type()
				name := e.name(obj)
				if rec, ok := t.Underlying().(*types.Struct); ok && !obj.IsAlias() {
					if e.record(t) {
						out.WriteString(e.recordDefinition(name, prefix, rec))
						break
					}
					derives := "Clone, Default, PartialEq"
					if !needsClone(t) {
						derives = "Clone, Copy, Default, PartialEq"
					}
					fmt.Fprintf(&out, "#[derive(%s)]\n%sstruct %s {\n", derives, prefix, name)
					for f := range rec.Fields() {
						fmt.Fprintf(&out, "pub %s: %s,\n", e.name(f), e.rust(f.Type()))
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
					out.WriteString("pub " + e.sentinelFunc(e.name(e.TypesInfo.Defs[v.Names[0]]), constant.StringVal(e.TypesInfo.Types[arg].Value)))
				} else if d.Tok == token.VAR {
					out.WriteString(e.bind(identsOf(v.Names), v.Values))
				} else {
					for _, id := range v.Names {
						c := e.TypesInfo.Defs[id].(*types.Const)
						if id.Name == "_" || !representable(c) {
							continue
						}
						typ := e.rust(c.Type())
						if is(c.Type(), types.IsString) {
							typ = "&str"
						}
						fmt.Fprintf(&out, "%sconst %s: %s = %s;\n", prefix, e.name(c), typ, literal(c.Val(), c.Type()))
					}
				}
			}
			out.WriteString(rules.TrailingMark(s.Pos(), s.End()))
		}
	}
	return out.String()
}

func representable(c *types.Const) bool {
	if c.Type() == types.Typ[types.UntypedInt] {
		_, ok := constant.Int64Val(c.Val())
		return ok
	}
	return true
}

func (e *writer) function(d *ast.FuncDecl) string {
	sig := e.fn.Sig
	var args, results, locals []string
	prefix := "pub "
	if d.Name.Name == "main" && sig.Recv() == nil {
		prefix = ""
	}
	if sig.Recv() != nil {
		prefix = "impl " + e.rust(sig.Recv().Type()) + " {\n" + prefix
		args = append(args, "mut self")
	}
	for v := range sig.Params().Variables() {
		name := e.name(v)
		if name == "_" || name == "" {
			name = "_"
		} else {
			name = "mut " + name
		}
		args = append(args, name+": "+e.rust(v.Type()))
	}
	for v := range sig.Results().Variables() {
		results = append(results, e.rust(v.Type()))
		if v.Name() != "" && v.Name() != "_" {
			locals = append(locals, "let mut "+e.name(v)+": "+e.rust(v.Type())+" = "+e.zero(v.Type())+";\n")
		}
	}
	head := prefix + "fn " + e.name(e.TypesInfo.Defs[d.Name]) + "(" + strings.Join(args, ", ") + ")"
	if e.results.functions[sig] {
		head += " -> Result<" + results[0] + ", Failure>"
	} else if len(results) > 0 {
		head += " -> " + tuple(results)
	}
	body := strings.Join(locals, "") + e.body(d.Body)
	if sig.Recv() != nil {
		body += "}\n"
	}
	return head + " {\n" + body + "}\n"
}

type File struct {
	Module, Rust string
	Main         bool
}

func allowed(names []string) string {
	if len(names) == 0 {
		return ""
	}
	return "#![allow(" + strings.Join(names, ", ") + ")]\n\n"
}

const fileStart = rules.FileHeader

func names(list []*node, name string) bool {
	return slices.ContainsFunc(list, func(n *node) bool { return n.text == name || names(n.kids, name) })
}

var (
	written = strings.Fields(`self Self super std derive Clone Copy Default PartialEq PartialOrd String str Vec HashMap
		bool true false i8 i16 i32 i64 isize u8 u16 u32 u64 usize f32 f64 v c i main main_go`)
	writtenAfterDot = strings.Fields(`len push extend insert remove iter into_iter enumerate cloned copied clone zip chars char_indices map get unwrap_or_default map_or_else
		wrapping_div wrapping_rem wrapping_neg contains starts_with ends_with trim to_string as_str sqrt abs floor ceil trunc`)
	readNames   = strings.Fields("gort Zero args Variadic lit fmt math strings strconv go_index go_div go_rem go_shl go_shr")
	readMethods = strings.Fields("runes get_ok range")
)
