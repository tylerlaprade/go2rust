package main

import (
	"go/ast"
	"go/token"
	"go/types"
	"sort"
	"strings"

	"golang.org/x/tools/go/ast/astutil"
)

// reservedNamePrefix starts the names of the temporaries the translation
// binds around translated Go expressions: __recv, __result, __guard.
const reservedNamePrefix = "__"

// renameReservedPrefixBindings renames each local variable, parameter,
// result and local constant whose name starts with reservedNamePrefix, so
// that no temporary bound in a block that reads it shadows it: a Go
// variable __recv passed to a method call read the call's receiver (#557).
// It runs once, on the program's own syntax, before the loader's rewrites:
// the names they add, as __slot_v and __cell_p, take the prefix too and
// keep it.
// Its identifiers take the name with a u in front, or with underscores
// after it as well when the package has an identifier spelled so already.
// A package-level name is a Rust item, which a temporary doesn't shadow,
// and a field or a method is reached through a selector; both keep their
// names. go/types keys its information by the identifier, so it stays
// with them.
func renameReservedPrefixBindings(info *types.Info, files []*ast.File) {
	if info == nil {
		return
	}
	taken := make(map[string]bool)
	for ident := range info.Defs {
		taken[ident.Name] = true
	}
	for ident := range info.Uses {
		taken[ident.Name] = true
	}
	renames := func(obj types.Object) bool {
		if obj == nil || !strings.HasPrefix(obj.Name(), reservedNamePrefix) || obj.Pkg() == nil || obj.Parent() == nil || obj.Parent() == obj.Pkg().Scope() {
			return false
		}
		switch o := obj.(type) {
		case *types.Var:
			return !o.IsField()
		case *types.Const:
			return true
		}
		return false
	}
	// Bindings that share a name share its new name, so they shadow one
	// another as they did. Each name renamed gets a new name of its own,
	// given in the names' order, so the names depend only on the program's
	// own names, and __x and __x_ beside a u__x don't both become u__x_.
	var originals []string
	seen := make(map[string]bool)
	for _, obj := range info.Defs {
		if renames(obj) && !seen[obj.Name()] {
			seen[obj.Name()] = true
			originals = append(originals, obj.Name())
		}
	}
	for _, obj := range info.Implicits {
		if renames(obj) && !seen[obj.Name()] {
			seen[obj.Name()] = true
			originals = append(originals, obj.Name())
		}
	}
	sort.Strings(originals)
	renamed := make(map[string]string, len(originals))
	for _, original := range originals {
		name := "u" + original
		for taken[name] {
			name += "_"
		}
		taken[name] = true
		renamed[original] = name
	}
	nameFor := func(obj types.Object) (string, bool) {
		if !renames(obj) {
			return "", false
		}
		name, ok := renamed[obj.Name()]
		if ok {
			// A rewrite that writes the binding's name anew, as range
			// over a function does, takes it from here (bindingName).
			renamedNilBindings[obj] = name
		}
		return name, ok
	}
	rename := func(ident *ast.Ident, obj types.Object) {
		// An identifier another pass has renamed already keeps its name.
		if ident == nil || obj == nil || ident.Name != obj.Name() {
			return
		}
		if name, ok := nameFor(obj); ok {
			ident.Name = name
		}
	}
	for ident, obj := range info.Defs {
		rename(ident, obj)
	}
	for ident, obj := range info.Uses {
		rename(ident, obj)
	}
	// switch __v := x.(type) declares a variable in each case, which
	// Implicits records; the header's identifier has no object of its own.
	for _, file := range files {
		ast.Inspect(file, func(n ast.Node) bool {
			ts, ok := n.(*ast.TypeSwitchStmt)
			if !ok {
				return true
			}
			assign, ok := ts.Assign.(*ast.AssignStmt)
			if !ok || len(assign.Lhs) != 1 {
				return true
			}
			ident, ok := assign.Lhs[0].(*ast.Ident)
			if !ok || !strings.HasPrefix(ident.Name, reservedNamePrefix) {
				return true
			}
			for _, stmt := range ts.Body.List {
				clause, ok := stmt.(*ast.CaseClause)
				if !ok {
					continue
				}
				if obj := info.Implicits[clause]; obj != nil && obj.Name() == ident.Name {
					if name, ok := nameFor(obj); ok {
						ident.Name = name
						break
					}
				}
			}
			return true
		})
	}
}

// normalizeProgramSyntax prepares a program's own syntax for translation,
// once, before the loader's rewrites: it renames the bindings that would
// meet the translation's temporaries and drops the declarations of blank
// types.
func normalizeProgramSyntax(info *types.Info, files []*ast.File) {
	renameReservedPrefixBindings(info, files)
	dropBlankTypeSpecs(files)
	desugarPromotedFields(info, files)
	desugarDereferencedPointerReceivers(info, files)
	makeCollectionConversionsExplicit(info, files)
}

// dropBlankTypeSpecs removes each `type _ T`: it declares no type a program
// can name, and _ is not a Rust identifier. A declaration left with no
// types goes too.
func dropBlankTypeSpecs(files []*ast.File) {
	for _, file := range files {
		astutil.Apply(file, func(c *astutil.Cursor) bool {
			var decl *ast.GenDecl
			switch n := c.Node().(type) {
			case *ast.GenDecl:
				decl = n
			case *ast.DeclStmt:
				decl, _ = n.Decl.(*ast.GenDecl)
			}
			if decl == nil || decl.Tok != token.TYPE {
				return true
			}
			kept := decl.Specs[:0]
			for _, spec := range decl.Specs {
				if typeSpec, ok := spec.(*ast.TypeSpec); ok && typeSpec.Name.Name == "_" {
					continue
				}
				kept = append(kept, spec)
			}
			decl.Specs = kept
			if len(kept) == 0 && c.Index() >= 0 {
				c.Delete()
				return false
			}
			return true
		}, nil)
	}
}
