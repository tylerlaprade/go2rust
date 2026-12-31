// Package prints finds the packages whose every use of fmt prints text
// that the Go types alone settle, and has them import the runtime's
// printer, gort::fmt, in fmt's place.
package prints

import (
	"go/ast"
	"go/constant"
	"go/types"
	"math"
	"slices"
	"strconv"
	"strings"
)

const Printer = "gort::fmt"

func Settled(info *types.Info, files []*ast.File) bool {
	settled := map[*ast.Ident]bool{}
	for _, f := range files {
		for _, group := range f.Comments {
			for _, c := range group.List {
				if fields := strings.Fields(c.Text); len(fields) > 2 && fields[0] == "//go:linkname" && strings.HasPrefix(fields[2], "fmt.") {
					return false
				}
			}
		}
		ast.Inspect(f, func(n ast.Node) bool {
			var call ast.Expr
			switch n := n.(type) {
			case *ast.ExprStmt:
				call = n.X
			case *ast.DeferStmt:
				call = n.Call
			case *ast.GoStmt:
				call = n.Call
			case *ast.CallExpr:
				if name := printing(info, n); name != nil && strings.HasPrefix(name.Name, "Sprint") {
					settled[name] = true
				}
				return true
			default:
				return true
			}
			if call, ok := ast.Unparen(call).(*ast.CallExpr); ok {
				if name := printing(info, call); name != nil {
					settled[name] = true
				}
			}
			return true
		})
	}
	for name, used := range info.Uses {
		if used.Pkg() != nil && used.Pkg().Path() == "fmt" && !settled[name] {
			return false
		}
	}
	return true
}

func printing(info *types.Info, call *ast.CallExpr) *ast.Ident {
	called, ok := ast.Unparen(call.Fun).(*ast.SelectorExpr)
	if !ok || call.Ellipsis.IsValid() {
		return nil
	}
	f, ok := info.Uses[called.Sel].(*types.Func)
	if !ok || f.Pkg() == nil || f.Pkg().Path() != "fmt" || f.Signature().Recv() != nil {
		return nil
	}
	operands := operandTypes(info, call)
	each := func(verb verb) bool {
		return !slices.ContainsFunc(operands, func(t types.Type) bool { return !verb.settles(t) })
	}
	switch f.Name() {
	case "Print", "Println", "Sprint", "Sprintln":
		if each(verb{letter: 'v'}) {
			return called.Sel
		}
	case "Printf", "Sprintf":
		if len(call.Args) > 0 && formatSettles(info.Types[call.Args[0]].Value, operands) {
			return called.Sel
		}
	}
	return nil
}

func operandTypes(info *types.Info, call *ast.CallExpr) []types.Type {
	var operands []types.Type
	for _, arg := range call.Args {
		if results, ok := info.TypeOf(arg).(*types.Tuple); ok {
			for v := range results.Variables() {
				operands = append(operands, v.Type())
			}
			continue
		}
		operands = append(operands, types.Default(info.TypeOf(arg)))
	}
	return operands
}

func formatSettles(format constant.Value, operands []types.Type) bool {
	if format == nil || format.Kind() != constant.String || len(operands) == 0 {
		return false
	}
	operands = operands[1:]
	rest := constant.StringVal(format)
	for {
		_, after, found := strings.Cut(rest, "%")
		if !found {
			return len(operands) == 0
		}
		v, after, ok := parseVerb(after)
		if !ok {
			return false
		}
		rest = after
		if v.letter == '%' {
			continue
		}
		if len(operands) == 0 || !v.settles(operands[0]) {
			return false
		}
		operands = operands[1:]
	}
}

type verb struct {
	letter    byte
	sharp     bool
	precision bool
}

const (
	widest         = math.MaxUint16
	settledLetters = "vtdboxXcsgGfFeE"
)

func parseVerb(text string) (v verb, rest string, ok bool) {
	flags := len(text) - len(strings.TrimLeft(text, "-+# 0"))
	v.sharp = strings.Contains(text[:flags], "#")
	text, ok = afterNumber(text[flags:])
	if !ok {
		return v, "", false
	}
	if after, dot := strings.CutPrefix(text, "."); dot {
		v.precision = true
		if text, ok = afterNumber(after); !ok {
			return v, "", false
		}
	}
	if text == "" {
		return v, "", false
	}
	v.letter = text[0]
	return v, text[1:], true
}

func afterNumber(text string) (string, bool) {
	rest := strings.TrimLeft(text, "0123456789")
	digits := text[:len(text)-len(rest)]
	if digits == "" {
		return rest, true
	}
	n, err := strconv.Atoi(digits)
	return rest, err == nil && n <= widest
}

func (v verb) settles(t types.Type) bool {
	if v.letter == 'T' {
		_, parameter := types.Unalias(t).(*types.TypeParam)
		return !parameter && !types.IsInterface(t) && !v.sharp && !untypedNil(t)
	}
	if strings.IndexByte(settledLetters, v.letter) < 0 {
		return false
	}
	if p, ok := t.Underlying().(*types.Pointer); ok {
		if v.letter != 'v' || v.sharp || printsItself(t) {
			return false
		}
		switch p.Elem().Underlying().(type) {
		case *types.Struct, *types.Slice, *types.Array, *types.Map:
			return v.settlesPart(p.Elem(), nil)
		}
		return false
	}
	return v.settlesPart(t, nil)
}

func (v verb) settlesPart(t types.Type, around []types.Type) bool {
	if _, parameter := types.Unalias(t).(*types.TypeParam); parameter || printsItself(t) || slices.ContainsFunc(around, func(other types.Type) bool { return types.Identical(t, other) }) {
		return false
	}
	around = append(slices.Clip(around), t)
	switch u := t.Underlying().(type) {
	case *types.Basic:
		return v.settlesBasic(u)
	case *types.Slice:
		return v.settlesPart(u.Elem(), around) || v.asText(u.Elem())
	case *types.Array:
		return v.settlesPart(u.Elem(), around) || v.asText(u.Elem())
	case *types.Map:
		return v.settlesPart(u.Key(), around) && v.settlesPart(u.Elem(), around)
	case *types.Struct:
		for field := range u.Fields() {
			if !v.settlesPart(field.Type(), around) {
				return false
			}
		}
		return !v.sharp || v.letter != 'v'
	case *types.Pointer, *types.Interface, *types.Chan, *types.Signature:
		return false
	default:
		panic("go2rust: no value has the type " + t.String())
	}
}

func (v verb) asText(elem types.Type) bool {
	b, ok := elem.Underlying().(*types.Basic)
	return ok && b.Kind() == types.Uint8 && strings.IndexByte("sxX", v.letter) >= 0
}

func (v verb) settlesBasic(b *types.Basic) bool {
	letters := ""
	switch info := b.Info(); {
	case info&types.IsBoolean != 0:
		letters = "vt"
	case info&types.IsInteger != 0:
		letters = "vdboxXc"
	case info&types.IsString != 0:
		letters = "vsxX"
	case info&types.IsFloat != 0 && v.precision:
		letters = "feEF"
	case info&types.IsFloat != 0:
		letters = "vgGfeEF"
	}
	if v.sharp {
		letters = strings.Map(func(letter rune) rune {
			if strings.ContainsRune("boxX", letter) {
				return letter
			}
			return -1
		}, letters)
	}
	return strings.IndexByte(letters, v.letter) >= 0
}

func untypedNil(t types.Type) bool {
	b, ok := t.(*types.Basic)
	return ok && b.Kind() == types.UntypedNil
}

func printsItself(t types.Type) bool {
	methods := types.NewMethodSet(t)
	return slices.ContainsFunc([]string{"Format", "GoString", "Error", "String"}, func(name string) bool { return methods.Lookup(nil, name) != nil })
}

func UsePrinter(p *types.Package, info *types.Info) *types.Package {
	printer := types.NewPackage(Printer, "fmt")
	names := map[types.Object]*types.PkgName{}
	replaced := func(imported types.Object) types.Object {
		name, ok := imported.(*types.PkgName)
		if !ok || name.Imported().Path() != "fmt" {
			return imported
		}
		if names[name] == nil {
			names[name] = types.NewPkgName(name.Pos(), p, name.Name(), printer)
		}
		return names[name]
	}
	for name, used := range info.Uses {
		switch used := used.(type) {
		case *types.PkgName:
			info.Uses[name] = replaced(used)
		case *types.Func:
			if used.Pkg() != nil && used.Pkg().Path() == "fmt" {
				if printer.Scope().Lookup(used.Name()) == nil {
					printer.Scope().Insert(types.NewFunc(used.Pos(), printer, used.Name(), used.Signature()))
				}
				info.Uses[name] = printer.Scope().Lookup(used.Name())
			}
		}
	}
	for name, imported := range info.Defs {
		info.Defs[name] = replaced(imported)
	}
	for node, imported := range info.Implicits {
		info.Implicits[node] = replaced(imported)
	}
	imports := slices.Clone(p.Imports())
	for i, imported := range imports {
		if imported.Path() == "fmt" {
			imports[i] = printer
		}
	}
	p.SetImports(imports)
	printer.MarkComplete()
	return printer
}
