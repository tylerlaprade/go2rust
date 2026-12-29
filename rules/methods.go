package rules

import (
	"fmt"
	"go/ast"
	"go/types"
	"slices"
	"strconv"
	"strings"
)

const methodsModule = "__methods" + ModuleSuffix

func isPointerMethod(sig *types.Signature) bool {
	if sig.Recv() == nil {
		return false
	}
	_, ok := types.Unalias(sig.Recv().Type()).(*types.Pointer)
	return ok
}

func receiverOf(sig *types.Signature) *types.Named {
	t := types.Unalias(sig.Recv().Type())
	if p, ok := t.(*types.Pointer); ok {
		t = types.Unalias(p.Elem())
	}
	return t.(*types.Named)
}

func (e *Emitter) signatureOf(d *ast.FuncDecl) *types.Signature {
	return e.facts.Types.Defs[d.Name].Type().(*types.Signature)
}

func (e *Emitter) pointerMethods(f *ast.File) []*ast.FuncDecl {
	var methods []*ast.FuncDecl
	for _, d := range f.Decls {
		if fd, ok := d.(*ast.FuncDecl); ok && fd.Name.Name != "_" && isPointerMethod(e.signatureOf(fd)) {
			methods = append(methods, fd)
		}
	}
	return methods
}

func (e *Emitter) gathered(f *ast.File, d *ast.FuncDecl) []*ast.FuncDecl {
	return slices.DeleteFunc(e.pointerMethods(f), func(o *ast.FuncDecl) bool { return e.methodsOf(o) != e.methodsOf(d) })
}

func (e *Emitter) methodTrait(f *ast.File, module string, d *ast.FuncDecl) string {
	declared := receiverOf(e.signatureOf(d)).Obj()
	name := strings.TrimPrefix(e.objName(declared), "r#") + "Methods"
	if declared.Pos() < f.FileStart || declared.Pos() > f.FileEnd {
		name += "In" + fileWord(module)
	}
	var headers []string
	for _, o := range e.pointerMethods(f) {
		header := e.methodsOf(o)
		if receiverOf(e.signatureOf(o)).Obj() == declared && !slices.Contains(headers, header) {
			headers = append(headers, header)
		}
	}
	if n := slices.Index(headers, e.methodsOf(d)); n > 0 {
		name += strconv.Itoa(n + 1)
	}
	for e.pkg.Scope().Lookup(name) != nil || isReservedName(name) {
		name += "_"
	}
	return name
}

func fileWord(module string) string {
	name := ""
	for _, word := range strings.Split(strings.TrimSuffix(module, ModuleSuffix), "_") {
		if word == "" || word[0] < 'a' || word[0] > 'z' || strings.ToLower(word) != word {
			return "_" + module
		}
		name += strings.ToUpper(word[:1]) + word[1:]
	}
	return name
}

func (e *Emitter) methodsDecl(f *ast.File, module string, d *ast.FuncDecl) (program, tables string) {
	sig := e.signatureOf(d)
	params, args := e.typeParams(typeParamList(sig.RecvTypeParams())), receiverArgs(sig)
	trait := e.methodTrait(f, module, d)
	var declared, written, support strings.Builder
	for _, m := range e.gathered(f, d) {
		e.tmp = 0
		decl, extra := e.decl(m)
		declared.WriteString(e.methodHead(m) + ";\n")
		written.WriteString(decl)
		support.WriteString(extra)
	}
	return fmt.Sprintf("pub trait %s%s {\n%s}\n\nimpl%s %s%s for Ptr<%s%s> {\n%s}\n\n",
		trait, params, declared.String(), params, trait, args, e.objName(receiverOf(sig).Obj()), args, written.String()), support.String()
}

func receiverArgs(sig *types.Signature) string {
	var names []string
	for _, tp := range typeParamList(sig.RecvTypeParams()) {
		names = append(names, tparamName(tp))
	}
	if len(names) == 0 {
		return ""
	}
	return "<" + strings.Join(names, ", ") + ">"
}

func (e *Emitter) methodHead(d *ast.FuncDecl) string {
	sig := e.signatureOf(d)
	saved := e.fn
	e.fn = e.facts.Funcs[d]
	defer func() { e.fn = saved }()
	params := []string{"self"}
	for i := range sig.Params().Len() {
		name := e.localName(sig.Params().At(i))
		if n := sig.Params().At(i).Name(); n == "" || n == "_" {
			name = "_"
		}
		params = append(params, name+": "+e.paramType(sig, i))
	}
	head := fmt.Sprintf("fn %s%s(%s)", e.functionIdent(d), e.typeParams(typeParamList(sig.TypeParams())), strings.Join(params, ", "))
	if res := e.tupleType(sig.Results()); res != "()" {
		head += " -> " + res
	}
	return head
}

func (e *Emitter) MethodTraits(f *ast.File, module string) []string {
	var traits []string
	for _, d := range e.pointerMethods(f) {
		if trait := e.methodTrait(f, module, d); !slices.Contains(traits, trait) {
			traits = append(traits, trait)
		}
	}
	return traits
}

func methodPackages(info *types.Info, p *types.Package, shapes []types.Type) []string {
	paths := map[string]bool{}
	add := func(m types.Object) {
		if f, ok := m.(*types.Func); ok && f.Pkg() != nil && f.Pkg() != p && !NativePackage(f.Pkg().Path()) && isPointerMethod(f.Signature()) {
			paths[f.Pkg().Path()] = true
		}
	}
	for _, sel := range info.Selections {
		add(sel.Obj())
	}
	for _, obj := range info.Defs {
		if tn, ok := obj.(*types.TypeName); ok && !tn.IsAlias() && !isTypeParam(tn.Type()) {
			shapes = append(shapes, tn.Type())
		}
	}
	for _, t := range shapes {
		if !isInterface(t) {
			for sel := range types.NewMethodSet(types.NewPointer(t)).Methods() {
				add(sel.Obj())
			}
		}
	}
	return sortedKeys(paths)
}

func methodImports(packages []string) []string {
	var uses []string
	for _, path := range packages {
		uses = append(uses, fmt.Sprintf("use %s::%s::*;\n", CrateName(path), methodsModule))
	}
	return uses
}

func methodSpelling(m *types.Func) string {
	sig := m.Signature()
	if isPointerMethod(sig) && isMethodOfPtr(m.Name()) || isInterface(sig.Recv().Type()) && isMethodOfIface(m.Name()) {
		return m.Name() + "_"
	}
	return memberIdent(m.Name())
}

func dotted(v string) string {
	r := unplaced(v)
	if strings.HasPrefix(r, "*") || strings.HasPrefix(r, "&") || strings.HasPrefix(r, "{") {
		return "(" + v + ")"
	}
	return v
}
