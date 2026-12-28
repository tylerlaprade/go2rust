package main

import (
	"go/ast"
	"go/types"
	"reflect"

	"golang.org/x/tools/go/packages"
)

// giveOwnSyntax gives each package a syntax tree of its own. A package that
// is built again for a test is loaded with the same trees each time, and
// translating it changes them.
func giveOwnSyntax(pkgs []*packages.Package) {
	taken := map[*ast.File]bool{}
	packages.Visit(pkgs, nil, func(p *packages.Package) {
		copies := map[ast.Node]ast.Node{}
		for i, file := range p.Syntax {
			if taken[file] {
				p.Syntax[i] = copyOf(reflect.ValueOf(file), copies).Interface().(*ast.File)
			}
			taken[file] = true
		}
		if len(copies) > 0 {
			p.TypesInfo = infoOf(p.TypesInfo, copies)
		}
	})
}

func copyOf(v reflect.Value, copies map[ast.Node]ast.Node) reflect.Value {
	switch v.Kind() {
	case reflect.Interface:
		if v.IsNil() {
			return v
		}
		return copyOf(v.Elem(), copies)
	case reflect.Slice:
		if v.IsNil() {
			return v
		}
		elems := reflect.MakeSlice(v.Type(), v.Len(), v.Len())
		for i := range v.Len() {
			elems.Index(i).Set(copyOf(v.Index(i), copies))
		}
		return elems
	case reflect.Pointer:
		node, ok := v.Interface().(ast.Node)
		if !ok || v.IsNil() {
			return v
		}
		if made := copies[node]; made != nil {
			return reflect.ValueOf(made)
		}
		made := reflect.New(v.Type().Elem())
		copies[node] = made.Interface().(ast.Node)
		for i := range v.Elem().NumField() {
			made.Elem().Field(i).Set(copyOf(v.Elem().Field(i), copies))
		}
		return made
	default:
		return v
	}
}

func infoOf(info *types.Info, copies map[ast.Node]ast.Node) *types.Info {
	own := *info
	own.Types = keyedBy(info.Types, copies)
	own.Instances = keyedBy(info.Instances, copies)
	own.Defs = keyedBy(info.Defs, copies)
	own.Uses = keyedBy(info.Uses, copies)
	own.Implicits = keyedBy(info.Implicits, copies)
	own.Selections = keyedBy(info.Selections, copies)
	own.Scopes = keyedBy(info.Scopes, copies)
	own.FileVersions = keyedBy(info.FileVersions, copies)
	own.InitOrder = make([]*types.Initializer, len(info.InitOrder))
	for i, set := range info.InitOrder {
		own.InitOrder[i] = &types.Initializer{Lhs: set.Lhs, Rhs: copied(set.Rhs, copies)}
	}
	return &own
}

func keyedBy[N interface {
	comparable
	ast.Node
}, V any](of map[N]V, copies map[ast.Node]ast.Node) map[N]V {
	own := make(map[N]V, len(of))
	for node, v := range of {
		own[copied(node, copies)] = v
	}
	return own
}

func copied[N ast.Node](node N, copies map[ast.Node]ast.Node) N {
	if made, ok := copies[node].(N); ok {
		return made
	}
	return node
}
