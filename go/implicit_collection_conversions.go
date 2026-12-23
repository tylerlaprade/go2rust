package main

import (
	"go/ast"
	"go/token"
	"go/types"
	"strconv"
)

// A defined slice or map type, type IDs []int or type Counter
// map[string]int, is written as a newtype over the collection's handle, and
// its underlying type as the handle itself. Go converts between the two
// without a conversion wherever a value of one is assigned to a slot of the
// other:
//
//	var raw []int = ids          // also raw = ids
//	func plain(s IDs) []int { return s }
//	take(raw)                    // func take(s IDs)
//	box{ids: raw}, []IDs{raw}, map[string]Counter{"k": m}
//	ch <- ids                    // ch chan []int
//
// Each of these is written as the conversion Go makes, []int(ids) or
// IDs(raw), before the program is translated, so every place that assigns
// a value writes it as the explicit conversion it already writes, which
// shares the handle as Go shares the slice's array or the map.
//
// The conversion is type-checked where the value is, and left out when the
// file cannot name the type there or the check gives another type.

// makeCollectionConversionsExplicit writes the implicit conversions above
// in the program's own packages.
func makeCollectionConversionsExplicit(info *types.Info, files []*ast.File) {
	if info == nil {
		return
	}
	pkg := packageOfDefs(info)
	if pkg == nil || isStdlibPackage(pkg.Path()) && pkg.Path() != "math/big" {
		return
	}
	for _, file := range files {
		c := &collectionConverter{info: info, pkg: pkg, file: file}
		c.walk(file, nil)
	}
}

type collectionConverter struct {
	info *types.Info
	pkg  *types.Package
	file *ast.File
}

// walk visits node, with results the result types of the function whose
// body it is in.
func (c *collectionConverter) walk(node ast.Node, results *types.Tuple) {
	ast.Inspect(node, func(n ast.Node) bool {
		switch n := n.(type) {
		case *ast.FuncDecl:
			if n == node || n.Body == nil {
				return n == node
			}
			var res *types.Tuple
			if fn, ok := c.info.Defs[n.Name].(*types.Func); ok {
				res = fn.Type().(*types.Signature).Results()
			}
			c.walk(n.Body, res)
			return false
		case *ast.FuncLit:
			if n == node {
				return true
			}
			var res *types.Tuple
			if sig, ok := types.Unalias(c.info.TypeOf(n)).(*types.Signature); ok {
				res = sig.Results()
			}
			c.walk(n.Body, res)
			return false
		case *ast.ReturnStmt:
			if results != nil && len(n.Results) == results.Len() {
				for i := range n.Results {
					c.convert(&n.Results[i], results.At(i).Type())
				}
			}
		case *ast.AssignStmt:
			c.assign(n)
		case *ast.ValueSpec:
			if n.Type != nil && len(n.Values) == len(n.Names) {
				target := c.info.TypeOf(n.Type)
				for i := range n.Values {
					c.convert(&n.Values[i], target)
				}
			}
		case *ast.SendStmt:
			if ch, ok := coreUnderlyingType(c.info.TypeOf(n.Chan)).(*types.Chan); ok {
				c.convert(&n.Value, ch.Elem())
			}
		case *ast.CallExpr:
			c.call(n)
		case *ast.CompositeLit:
			c.compositeLit(n)
		}
		return true
	})
}

func (c *collectionConverter) assign(n *ast.AssignStmt) {
	if len(n.Lhs) != len(n.Rhs) {
		return
	}
	switch n.Tok {
	case token.ASSIGN:
	case token.DEFINE:
	default:
		return
	}
	for i, lhs := range n.Lhs {
		if ident, ok := lhs.(*ast.Ident); ok {
			if ident.Name == "_" {
				continue
			}
			// := declares a variable of the value's own type; one it
			// declared before is assigned.
			if n.Tok == token.DEFINE && c.info.Defs[ident] != nil {
				continue
			}
		}
		c.convert(&n.Rhs[i], c.info.TypeOf(lhs))
	}
}

func (c *collectionConverter) call(call *ast.CallExpr) {
	if tv, ok := c.info.Types[call.Fun]; ok && tv.IsType() {
		return
	}
	if ident, ok := ast.Unparen(call.Fun).(*ast.Ident); ok {
		if builtin, ok := c.info.Uses[ident].(*types.Builtin); ok {
			// append(s, x) assigns x to an element of s.
			if builtin.Name() == "append" && !call.Ellipsis.IsValid() && len(call.Args) > 1 {
				if slice, ok := coreUnderlyingType(c.info.TypeOf(call.Args[0])).(*types.Slice); ok {
					for i := 1; i < len(call.Args); i++ {
						c.convert(&call.Args[i], slice.Elem())
					}
				}
			}
			return
		}
	}
	sig, ok := coreUnderlyingType(c.info.TypeOf(call.Fun)).(*types.Signature)
	if !ok {
		return
	}
	params := sig.Params()
	if params.Len() == 0 {
		return
	}
	if len(call.Args) == 1 && params.Len() > 1 {
		// f(g()) passes g's results.
		return
	}
	for i := range call.Args {
		var target types.Type
		switch {
		case sig.Variadic() && i >= params.Len()-1:
			last := params.At(params.Len() - 1).Type()
			if call.Ellipsis.IsValid() {
				target = last
			} else if slice, ok := types.Unalias(last).(*types.Slice); ok {
				target = slice.Elem()
			}
		case i < params.Len():
			target = params.At(i).Type()
		}
		if target != nil {
			c.convert(&call.Args[i], target)
		}
	}
}

func (c *collectionConverter) compositeLit(lit *ast.CompositeLit) {
	typ := c.info.TypeOf(lit)
	if typ == nil {
		return
	}
	switch u := coreUnderlyingType(typ).(type) {
	case *types.Struct:
		for i, elt := range lit.Elts {
			if kv, ok := elt.(*ast.KeyValueExpr); ok {
				key, ok := kv.Key.(*ast.Ident)
				if !ok {
					continue
				}
				for j := 0; j < u.NumFields(); j++ {
					if u.Field(j).Name() == key.Name {
						c.convert(&kv.Value, u.Field(j).Type())
						break
					}
				}
				continue
			}
			if i < u.NumFields() {
				c.convert(&lit.Elts[i], u.Field(i).Type())
			}
		}
	case *types.Slice:
		c.elements(lit, u.Elem())
	case *types.Array:
		c.elements(lit, u.Elem())
	case *types.Map:
		for _, elt := range lit.Elts {
			if kv, ok := elt.(*ast.KeyValueExpr); ok {
				c.convert(&kv.Key, u.Key())
				c.convert(&kv.Value, u.Elem())
			}
		}
	}
}

func (c *collectionConverter) elements(lit *ast.CompositeLit, elem types.Type) {
	for i, elt := range lit.Elts {
		if kv, ok := elt.(*ast.KeyValueExpr); ok {
			c.convert(&kv.Value, elem)
			continue
		}
		c.convert(&lit.Elts[i], elem)
	}
}

// convert writes the value *slot as a conversion to target when Go
// converts it there implicitly between a defined slice or map type and its
// underlying type.
func (c *collectionConverter) convert(slot *ast.Expr, target types.Type) {
	value := *slot
	if value == nil || target == nil {
		return
	}
	if _, ok := value.(*ast.CompositeLit); ok {
		// An elided literal already has the slot's type.
		if c.info.TypeOf(value) != nil && types.Identical(c.info.TypeOf(value), target) {
			return
		}
	}
	if !implicitCollectionConversion(c.info.TypeOf(value), target) || containsFuncLit(value) {
		return
	}
	typeExpr := c.typeExpr(target, value.Pos())
	if typeExpr == nil {
		return
	}
	conversion := &ast.CallExpr{Fun: typeExpr, Lparen: value.Pos(), Args: []ast.Expr{value}, Rparen: value.End()}
	if err := types.CheckExpr(token.NewFileSet(), c.pkg, value.Pos(), conversion, c.info); err != nil {
		return
	}
	if tv, ok := c.info.Types[conversion]; !ok || !types.Identical(tv.Type, target) {
		return
	}
	*slot = conversion
}

// implicitCollectionConversion reports whether a value of type from
// assigned to a slot of type to is converted between a defined slice or
// map type and its underlying type.
func implicitCollectionConversion(from, to types.Type) bool {
	if from == nil || to == nil || types.Identical(from, to) {
		return false
	}
	from, to = types.Unalias(from), types.Unalias(to)
	switch from.Underlying().(type) {
	case *types.Slice, *types.Map:
	default:
		return false
	}
	if !types.Identical(from.Underlying(), to.Underlying()) {
		return false
	}
	_, fromNamed := from.(*types.Named)
	_, toNamed := to.(*types.Named)
	if fromNamed == toNamed {
		return false
	}
	return !typeMentionsTypeParam(from) && !typeMentionsTypeParam(to)
}

// typeExpr is an expression naming typ in the file at pos, or nil when the
// file cannot name it.
func (c *collectionConverter) typeExpr(typ types.Type, pos token.Pos) ast.Expr {
	ident := func(name string) *ast.Ident { return &ast.Ident{NamePos: pos, Name: name} }
	switch t := types.Unalias(typ).(type) {
	case *types.Basic:
		if t.Info()&types.IsUntyped != 0 || t.Kind() == types.UnsafePointer || t.Kind() == types.Invalid {
			return nil
		}
		return ident(t.Name())
	case *types.Named:
		obj := t.Obj()
		var base ast.Expr
		switch {
		case obj.Pkg() == nil || obj.Pkg() == c.pkg:
			base = ident(obj.Name())
		default:
			name := c.importName(obj.Pkg())
			if name == "" {
				return nil
			}
			base = &ast.SelectorExpr{X: ident(name), Sel: ident(obj.Name())}
		}
		args := t.TypeArgs()
		if args == nil || args.Len() == 0 {
			return base
		}
		indices := make([]ast.Expr, args.Len())
		for i := range indices {
			if indices[i] = c.typeExpr(args.At(i), pos); indices[i] == nil {
				return nil
			}
		}
		if len(indices) == 1 {
			return &ast.IndexExpr{X: base, Lbrack: pos, Index: indices[0], Rbrack: pos}
		}
		return &ast.IndexListExpr{X: base, Lbrack: pos, Indices: indices, Rbrack: pos}
	case *types.Slice:
		if elem := c.typeExpr(t.Elem(), pos); elem != nil {
			return &ast.ArrayType{Lbrack: pos, Elt: elem}
		}
	case *types.Array:
		if elem := c.typeExpr(t.Elem(), pos); elem != nil {
			return &ast.ArrayType{Lbrack: pos, Len: &ast.BasicLit{ValuePos: pos, Kind: token.INT, Value: strconv.FormatInt(t.Len(), 10)}, Elt: elem}
		}
	case *types.Map:
		key, value := c.typeExpr(t.Key(), pos), c.typeExpr(t.Elem(), pos)
		if key != nil && value != nil {
			return &ast.MapType{Map: pos, Key: key, Value: value}
		}
	case *types.Pointer:
		if elem := c.typeExpr(t.Elem(), pos); elem != nil {
			return &ast.StarExpr{Star: pos, X: elem}
		}
	case *types.Chan:
		if elem := c.typeExpr(t.Elem(), pos); elem != nil {
			dir := ast.SEND | ast.RECV
			switch t.Dir() {
			case types.SendOnly:
				dir = ast.SEND
			case types.RecvOnly:
				dir = ast.RECV
			}
			return &ast.ChanType{Begin: pos, Arrow: token.NoPos, Dir: dir, Value: elem}
		}
	case *types.Interface:
		if t.Empty() {
			return ident("any")
		}
	}
	return nil
}

// importName is the name the file gives the package it imports, or "" when
// it does not import it under a name.
func (c *collectionConverter) importName(pkg *types.Package) string {
	for _, spec := range c.file.Imports {
		path, err := strconv.Unquote(spec.Path.Value)
		if err != nil || path != pkg.Path() {
			continue
		}
		if spec.Name == nil {
			return pkg.Name()
		}
		if spec.Name.Name == "_" || spec.Name.Name == "." {
			return ""
		}
		return spec.Name.Name
	}
	return ""
}
