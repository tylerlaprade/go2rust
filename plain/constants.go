package plain

import (
	"fmt"
	"go/ast"
	"go/token"
	"go/types"
	"slices"
	"strings"

	"go2rust/rules"
)

type constantDecl struct {
	spec  *ast.ValueSpec
	local bool
}

func (e *writer) finishConstants(files []File) {
	if len(e.constantDecls) == 0 {
		return
	}
	inUse := map[types.Object]bool{}
	for _, obj := range e.TypesInfo.Uses {
		inUse[obj] = true
	}
	for grown := true; grown; {
		grown = false
		for _, d := range e.constantDecls {
			for _, id := range d.spec.Names {
				c := e.TypesInfo.Defs[id].(*types.Const)
				if (e.constants[c] || e.visible[c] || !inUse[c]) && e.declared[c] == "" && id.Name != "_" && representable(c) {
					e.declared[c] = e.declaredValue(c, d.spec)
					e.constants[c] = true
					grown = true
				}
			}
		}
	}
	uses := map[*types.Const]token.Pos{}
	for id, obj := range e.TypesInfo.Uses {
		c, ok := obj.(*types.Const)
		if !ok || c.Pkg() != e.Package.Types || e.constants[c] {
			continue
		}
		at := token.NoPos
		for n := ast.Node(id); n != nil; n = e.parents[n] {
			if _, ok := n.(ast.Stmt); ok {
				switch e.parents[n].(type) {
				case *ast.BlockStmt, *ast.CaseClause:
					at = n.Pos()
				}
				if at.IsValid() {
					break
				}
			}
		}
		if prev, ok := uses[c]; !ok || at.IsValid() && (!prev.IsValid() || at < prev) {
			uses[c] = at
		}
	}
	var edits []string
	moved := map[*ast.CommentGroup]bool{}
	for _, d := range e.constantDecls {
		v := d.spec
		var text strings.Builder
		var at token.Pos
		for _, id := range v.Names {
			c := e.TypesInfo.Defs[id].(*types.Const)
			if pos, ok := uses[c]; ok {
				if !at.IsValid() || pos.IsValid() && pos < at {
					at = pos
				}
				continue
			}
			if id.Name == "_" || !representable(c) {
				continue
			}
			prefix := e.visibility(c)
			if d.local {
				prefix = ""
			}
			typ := e.rust(c.Type())
			if is(c.Type(), types.IsString) && e.textOf(c.Type()) == nil {
				typ = "&str"
			}
			fmt.Fprintf(&text, "%sconst %s: %s = %s;\n", prefix, e.name(c), typ, e.declared[c])
		}
		mark := rules.DocMark(v.Pos())
		edits = append(edits, mark, mark+text.String())
		if text.Len() != 0 || !at.IsValid() {
			continue
		}
		doc := v.Doc
		if group, ok := e.parents[v].(*ast.GenDecl); ok && !group.Lparen.IsValid() {
			doc = group.Doc
		}
		for i := range files {
			f := &files[i]
			if !strings.Contains(f.Rust, rules.CommentMark(at)) {
				continue
			}
			for _, group := range []*ast.CommentGroup{doc, v.Comment} {
				if group == nil {
					continue
				}
				moved[group] = true
				if f.Comments == nil {
					f.Comments = map[token.Pos][]*ast.CommentGroup{}
				}
				f.Comments[at] = append(f.Comments[at], group)
			}
			break
		}
	}
	replace := strings.NewReplacer(edits...)
	for i := range files {
		f := &files[i]
		f.Rust = replace.Replace(f.Rust)
		if len(moved) != 0 {
			source := *f.Source
			source.Comments = slices.DeleteFunc(slices.Clone(source.Comments), func(g *ast.CommentGroup) bool { return moved[g] })
			f.Source = &source
		}
	}
}
