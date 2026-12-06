package main

import (
	"bytes"
	"fmt"
	"go/ast"
	"go/parser"
	"go/printer"
	"go/token"
	"go/types"
	"os"
	"sort"
	"strconv"
	"strings"

	"golang.org/x/tools/go/ast/astutil"
)

// A pointer value is the handle of the cell it points at,
// Rc<RefCell<Option<T>>>, and a pointer variable or field holds that handle
// with no cell of its own. So &p of a pointer p cannot point at p: it made a
// new cell holding a copy of p's handle, and *pp = q copied q's node into the
// node that *pp pointed at. That copy built a cycle when the new node pointed
// back at the old one:
//
//	func push(pp **Node, v int) { *pp = &Node{v, *pp} }
//
// rewritePointerSlots rewrites the main package in Go before it is
// translated. Each pointer-to-pointer type **T becomes a slot, a struct of
// two functions that read and rebind the pointer it points at:
//
//	type __ptrSlot_Node struct {
//		get func() *Node
//		set func(*Node)
//	}
//
//	func push(pp __ptrSlot_Node, v int) { pp.set(&Node{v, pp.get()}) }
//
//	push(__ptrSlot_Node{get: func() *Node { return head }, set: func(__slot_v *Node) { head = __slot_v }}, 1)
//
// &x, &s.f and &a[i] become slots whose functions read and assign x, s.f
// and a[i]; *pp becomes pp.get(), *pp = q becomes pp.set(q), pp == nil
// becomes pp.get == nil, and a nil **T becomes the zero slot. A multiple
// assignment to *pp, as in *pp, ok = <-ch, becomes a block that assigns a
// variable in place of *pp and then sets the slot with it. A variable a
// slot's set function assigns is a variable a closure rebinds, which
// boxCapturedReboundVariables gives a cell.
//
// The rewrite applies only when every use of a **T value is one of those
// forms. A &x that is converted to an interface, as json.Unmarshal(b, &p)
// does, stays as it is. Any other use, such as comparing two **T values,
// keeps the package as it was, as does a rewrite that does not type-check.

const (
	pointerSlotTypePrefix = "__ptrSlot_"
	pointerSlotGet        = "get"
	pointerSlotSet        = "set"
)

// rewritePointerSlots returns the rewritten files of the package path, or
// false when the package has no **T or cannot be rewritten. info is the
// package's type information. The files are not changed; the result is
// parsed anew, into fset.
func rewritePointerSlots(path string, files []*ast.File, fset *token.FileSet, info *types.Info, imp types.Importer) ([]*ast.File, bool) {
	if info == nil || fset == nil || len(files) == 0 || !typesInfoHasPointerSlotType(info) {
		return nil, false
	}
	for _, file := range files {
		if fileHasDirectiveComments(file) {
			pointerSlotDebugf("%s: a file has //go: directives", path)
			return nil, false
		}
	}
	// Work on a copy, so the files stay as they are when the rewrite stops.
	copies, ok := reparseGoFiles(files, fset, true)
	if !ok {
		return nil, false
	}
	ti, err := NewTypeInfoWithImporter(path, copies, fset, imp)
	if err != nil || ti == nil || ti.info == nil || ti.pkg == nil {
		pointerSlotDebugf("%s: the copy does not type-check: %v", path, err)
		return nil, false
	}
	r := &pointerSlotRewriter{
		info:    ti.info,
		pkg:     ti.pkg,
		slots:   map[string]*pointerSlot{},
		actions: map[ast.Node]pointerSlotAction{},

		slotVars:         map[*types.Var]bool{},
		keptAddrVars:     map[*types.Var]bool{},
		unboxableVars:    map[*types.Var]bool{},
		sourceNames:      map[string]bool{},
		multiAssignSlots: map[*ast.AssignStmt]map[int]*pointerSlot{},
		commPrefix:       map[*ast.CommClause]ast.Stmt{},
	}
	for _, file := range copies {
		ast.Inspect(file, func(n ast.Node) bool {
			if id, ok := n.(*ast.Ident); ok {
				r.sourceNames[id.Name] = true
			}
			return true
		})
	}
	for _, file := range copies {
		r.analyze(file)
		if r.err != nil {
			pointerSlotDebugf("%s: %v", path, r.err)
			return nil, false
		}
	}
	// A method of the package can satisfy an interface of another package,
	// which keeps its **T: the rewritten method would no longer match it.
	if name, ok := r.slottedMethodOfImportedInterface(copies); ok {
		pointerSlotDebugf("%s: the method %s may implement an interface of another package", path, name)
		return nil, false
	}
	// A slot's set function assigns a local variable from a closure, which
	// reaches the variable only once boxCapturedReboundVariables gives it
	// a cell.
	for v := range r.slotVars {
		if r.keptAddrVars[v] || r.unboxableVars[v] || !boxableVarType(v.Type()) {
			pointerSlotDebugf("%s: the variable %s cannot get a cell", path, v.Name())
			return nil, false
		}
	}
	if !r.rewritesAnything() {
		return nil, false
	}
	for _, file := range copies {
		r.apply(file)
		if r.err != nil {
			pointerSlotDebugf("%s: %v", path, r.err)
			return nil, false
		}
	}
	copies[0].Decls = append(copies[0].Decls, r.slotDecls()...)
	// The rewritten nodes have no positions, so the files are printed and
	// parsed again. Comments are left out: the printer places a comment
	// by position, and could put one between tokens of a new node.
	out, ok := reparseGoFiles(copies, fset, false)
	if !ok {
		return nil, false
	}
	return out, true
}

func (r *pointerSlotRewriter) rewritesAnything() bool {
	for _, action := range r.actions {
		if action.kind != slotActionSkip {
			return true
		}
	}
	return false
}

func pointerSlotDebugf(format string, args ...any) {
	if os.Getenv("GO2RUST_DEBUG_PTRSLOT") != "" {
		fmt.Fprintf(os.Stderr, "Note: **T kept as it is: "+format+"\n", args...)
	}
}

func fileHasDirectiveComments(file *ast.File) bool {
	for _, group := range file.Comments {
		for _, comment := range group.List {
			if strings.HasPrefix(comment.Text, "//go:") || strings.HasPrefix(comment.Text, "//line ") {
				return true
			}
		}
	}
	for _, spec := range file.Imports {
		if spec.Path != nil && spec.Path.Value == `"C"` {
			return true
		}
	}
	return false
}

// topLevelDirectiveComments returns the //go: directives of file that
// stand between its declarations, each alone in a group: a rewrite that
// prints the file again without its comments, which the printer places by
// position, keeps these. //go:build and //go:generate are left out, as
// neither matters once the file is in the build. ok is false when the file
// has a directive that cannot be kept so: a //line directive, a //go:
// directive inside a declaration, or cgo.
func topLevelDirectiveComments(file *ast.File) (directives []*ast.CommentGroup, ok bool) {
	for _, spec := range file.Imports {
		if spec.Path != nil && spec.Path.Value == `"C"` {
			return nil, false
		}
	}
	for _, group := range file.Comments {
		for _, comment := range group.List {
			if strings.HasPrefix(comment.Text, "//line ") {
				return nil, false
			}
			if !strings.HasPrefix(comment.Text, "//go:") || strings.HasPrefix(comment.Text, "//go:build") || strings.HasPrefix(comment.Text, "//go:generate") {
				continue
			}
			for _, decl := range file.Decls {
				if decl.Pos() <= comment.Pos() && comment.Pos() < decl.End() {
					return nil, false
				}
			}
			directives = append(directives, &ast.CommentGroup{List: []*ast.Comment{comment}})
		}
	}
	return directives, true
}

// reparseGoFiles prints each file and parses it again into fset, under the
// file's own name. A file printed without its comments keeps its top-level
// directives (topLevelDirectiveComments).
func reparseGoFiles(files []*ast.File, fset *token.FileSet, comments bool) ([]*ast.File, bool) {
	out := make([]*ast.File, 0, len(files))
	for _, file := range files {
		name := fset.Position(file.Package).Filename
		keptDirectives := false
		if !comments {
			// The //go: directives between the declarations, such as the
			// //go:linkname of a function declared without a body, are
			// the comments the file cannot lose.
			file.Comments, _ = topLevelDirectiveComments(file)
			keptDirectives = len(file.Comments) > 0
		}
		var buf bytes.Buffer
		cfg := printer.Config{Mode: printer.UseSpaces | printer.TabIndent, Tabwidth: 8}
		if err := cfg.Fprint(&buf, fset, file); err != nil {
			pointerSlotDebugf("printing %s: %v", name, err)
			return nil, false
		}
		if !comments && os.Getenv("GO2RUST_DEBUG_PTRSLOT") == "dump" {
			fmt.Fprintf(os.Stderr, "// %s after the **T rewrite\n%s\n", name, buf.String())
		}
		mode := parser.SkipObjectResolution
		if comments || keptDirectives {
			mode |= parser.ParseComments
		}
		parsed, err := parser.ParseFile(fset, name, buf.Bytes(), mode)
		if err != nil {
			pointerSlotDebugf("parsing %s again: %v", name, err)
			return nil, false
		}
		out = append(out, parsed)
	}
	return out, true
}

// pointerSlotHeld returns H of a **T type, the pointer type *T its slot
// holds: t is a pointer, not a defined type, to a pointer. A map or a
// channel is a handle with no cell of its own too, so a pointer to one is
// a slot as well.
func pointerSlotHeld(t types.Type) (types.Type, bool) {
	if t == nil {
		return nil, false
	}
	outer, ok := types.Unalias(t).(*types.Pointer)
	if !ok {
		return nil, false
	}
	switch outer.Elem().Underlying().(type) {
	case *types.Pointer, *types.Map, *types.Chan:
		return outer.Elem(), true
	}
	return nil, false
}

func typesInfoHasPointerSlotType(info *types.Info) bool {
	for _, tv := range info.Types {
		if _, ok := pointerSlotHeld(tv.Type); ok {
			return true
		}
	}
	return false
}

type pointerSlot struct {
	name string
	held types.Type
}

type pointerSlotActionKind int

const (
	// A type expression **T: the slot type.
	slotActionType pointerSlotActionKind = iota + 1
	// &x of a variable.
	slotActionAddrVar
	// &e.f of a field.
	slotActionAddrField
	// &a[i] of a slice or array element.
	slotActionAddrIndex
	// *pp read.
	slotActionDeref
	// *pp = v.
	slotActionAssign
	// pp == nil or pp != nil.
	slotActionNilCompare
	// nil where a **T is expected.
	slotActionNil
	// new(*T).
	slotActionNew
	// &M{...} of a map literal.
	slotActionAddrLit
	// *pp, ok = v, a multiple assignment with *pp among its targets.
	slotActionMultiAssign
	// A node a parent action rewrites.
	slotActionSkip
)

type pointerSlotAction struct {
	kind pointerSlotActionKind
	slot *pointerSlot
	// slotActionAddrField: the owner is a pointer, not an addressable
	// struct value.
	ownerIsPointer bool
	ownerType      types.Type
	// slotActionAddrIndex: the indexed value is a slice, an array, or a
	// pointer to an array, and the index's type.
	indexedType types.Type
	indexType   types.Type
	// slotActionNilCompare: the slot side of the comparison.
	slotSide int
}

type pointerSlotRewriter struct {
	info    *types.Info
	pkg     *types.Package
	slots   map[string]*pointerSlot
	actions map[ast.Node]pointerSlotAction
	err     error
	stack   []ast.Node
	funcs   []*types.Signature
	nextVar int
	// slotVars are the local variables a slot assigns, and keptAddrVars
	// those whose address is taken and kept as a **T, converted to an
	// interface. unboxableVars are locals boxCapturedReboundVariables
	// does not give a cell: named results and range variables.
	slotVars      map[*types.Var]bool
	keptAddrVars  map[*types.Var]bool
	unboxableVars map[*types.Var]bool
	// sourceNames are the identifiers of the package, which the names of
	// the rewrite's own variables must not shadow.
	sourceNames map[string]bool
	// multiAssignSlots are the slots of the *pp targets of each multiple
	// assignment slotActionMultiAssign rewrites, by the target's index.
	multiAssignSlots map[*ast.AssignStmt]map[int]*pointerSlot
	// commPrefix holds, for a select case whose receive assigns *pp, the
	// statement that assigns it from the case's temporaries, which goes
	// first in the case's body.
	commPrefix map[*ast.CommClause]ast.Stmt
}

func (r *pointerSlotRewriter) fail(format string, args ...any) {
	if r.err == nil {
		r.err = fmt.Errorf(format, args...)
	}
}

func (r *pointerSlotRewriter) slotFor(held types.Type) *pointerSlot {
	for _, slot := range r.slots {
		if types.Identical(slot.held, held) {
			return slot
		}
	}
	key := types.TypeString(held, nil)
	if _, ok := r.typeExpr(held); !ok {
		r.fail("the slot of %s cannot name its type", key)
		return nil
	}
	base := pointerSlotTypePrefix + sanitizeSlotName(types.TypeString(held, func(*types.Package) string { return "" }))
	name := base
	for i := 2; r.slots[name] != nil || r.pkg.Scope().Lookup(name) != nil; i++ {
		name = base + "_" + strconv.Itoa(i)
	}
	slot := &pointerSlot{name: name, held: held}
	r.slots[name] = slot
	return slot
}

func sanitizeSlotName(s string) string {
	s = strings.TrimLeft(s, "*")
	var b strings.Builder
	for _, c := range s {
		if c == '_' || c >= '0' && c <= '9' || c >= 'a' && c <= 'z' || c >= 'A' && c <= 'Z' {
			b.WriteRune(c)
		} else {
			b.WriteRune('_')
		}
	}
	return b.String()
}

// typeExpr writes t in Go, for the types a slot's functions name: this
// package's defined types, predeclared types, and pointers, slices and
// arrays of them.
func (r *pointerSlotRewriter) typeExpr(t types.Type) (ast.Expr, bool) {
	switch t := types.Unalias(t).(type) {
	case *types.Interface:
		// The empty interface, any; another interface type has methods
		// the rewrite does not write out.
		if t.Empty() {
			return &ast.InterfaceType{Methods: &ast.FieldList{}}, true
		}
		return nil, false
	case *types.Basic:
		if t.Info()&types.IsUntyped != 0 {
			return nil, false
		}
		return ast.NewIdent(t.Name()), true
	case *types.Named:
		obj := t.Obj()
		if obj == nil || t.TypeArgs().Len() > 0 || t.TypeParams().Len() > 0 {
			return nil, false
		}
		if obj.Pkg() == nil {
			return ast.NewIdent(obj.Name()), true
		}
		if obj.Pkg() != r.pkg || obj.Parent() != r.pkg.Scope() {
			return nil, false
		}
		return ast.NewIdent(obj.Name()), true
	case *types.Pointer:
		if slot, ok := pointerSlotHeld(t); ok {
			if s := r.slotFor(slot); s != nil {
				return ast.NewIdent(s.name), true
			}
			return nil, false
		}
		elem, ok := r.typeExpr(t.Elem())
		if !ok {
			return nil, false
		}
		return &ast.StarExpr{X: elem}, true
	case *types.Slice:
		elem, ok := r.typeExpr(t.Elem())
		if !ok {
			return nil, false
		}
		return &ast.ArrayType{Elt: elem}, true
	case *types.Array:
		elem, ok := r.typeExpr(t.Elem())
		if !ok {
			return nil, false
		}
		return &ast.ArrayType{Len: &ast.BasicLit{Kind: token.INT, Value: strconv.FormatInt(t.Len(), 10)}, Elt: elem}, true
	case *types.Map:
		key, ok := r.typeExpr(t.Key())
		if !ok {
			return nil, false
		}
		value, ok := r.typeExpr(t.Elem())
		if !ok {
			return nil, false
		}
		return &ast.MapType{Key: key, Value: value}, true
	case *types.Chan:
		elem, ok := r.typeExpr(t.Elem())
		if !ok {
			return nil, false
		}
		dir := ast.SEND | ast.RECV
		switch t.Dir() {
		case types.SendOnly:
			dir = ast.SEND
		case types.RecvOnly:
			dir = ast.RECV
		}
		return &ast.ChanType{Dir: dir, Value: elem}, true
	default:
		return nil, false
	}
}

func (r *pointerSlotRewriter) typeOf(e ast.Expr) types.Type {
	if tv, ok := r.info.Types[e]; ok {
		return tv.Type
	}
	if id, ok := e.(*ast.Ident); ok {
		if obj := r.info.ObjectOf(id); obj != nil {
			return obj.Type()
		}
	}
	return nil
}

func (r *pointerSlotRewriter) isNilIdent(e ast.Expr) bool {
	id, ok := ast.Unparen(e).(*ast.Ident)
	return ok && r.info.Uses[id] == types.Universe.Lookup("nil")
}

// analyze records the action for each node of file that the rewrite
// changes.
func (r *pointerSlotRewriter) analyze(file *ast.File) {
	ast.Inspect(file, func(n ast.Node) bool {
		if r.err != nil {
			return false
		}
		if n == nil {
			top := r.stack[len(r.stack)-1]
			r.stack = r.stack[:len(r.stack)-1]
			switch top.(type) {
			case *ast.FuncDecl, *ast.FuncLit:
				r.funcs = r.funcs[:len(r.funcs)-1]
			}
			return false
		}
		r.stack = append(r.stack, n)
		switch fn := n.(type) {
		case *ast.FuncDecl:
			var sig *types.Signature
			if obj, ok := r.info.Defs[fn.Name].(*types.Func); ok {
				sig, _ = obj.Type().(*types.Signature)
			}
			if fn.Type.TypeParams != nil && len(fn.Type.TypeParams.List) > 0 && r.subtreeHasSlotType(fn) {
				r.fail("generic function %s uses **T", fn.Name.Name)
			}
			r.funcs = append(r.funcs, sig)
		case *ast.FuncLit:
			sig, _ := r.typeOf(fn).(*types.Signature)
			r.funcs = append(r.funcs, sig)
		case *ast.TypeSpec:
			if fn.TypeParams != nil && len(fn.TypeParams.List) > 0 && r.subtreeHasSlotType(fn) {
				r.fail("generic type %s uses **T", fn.Name.Name)
			}
		case *ast.FuncType:
			if fn.Results != nil {
				for _, field := range fn.Results.List {
					for _, name := range field.Names {
						if v, ok := r.info.Defs[name].(*types.Var); ok {
							r.unboxableVars[v] = true
						}
					}
				}
			}
		case *ast.RangeStmt:
			for _, e := range []ast.Expr{fn.Key, fn.Value} {
				if id, ok := e.(*ast.Ident); ok {
					if v, ok := r.info.ObjectOf(id).(*types.Var); ok {
						r.unboxableVars[v] = true
					}
				}
			}
		}
		if e, ok := n.(ast.Expr); ok {
			r.analyzeExpr(e)
		}
		return true
	})
}

func (r *pointerSlotRewriter) subtreeHasSlotType(n ast.Node) bool {
	found := false
	ast.Inspect(n, func(n ast.Node) bool {
		if e, ok := n.(ast.Expr); ok && !found {
			if _, ok := pointerSlotHeld(r.typeOf(e)); ok {
				found = true
			}
		}
		return !found
	})
	return found
}

func (r *pointerSlotRewriter) analyzeExpr(e ast.Expr) {
	if _, skip := r.actions[e]; skip {
		return
	}
	tv, hasType := r.info.Types[e]
	if hasType && tv.IsType() {
		if held, ok := pointerSlotHeld(tv.Type); ok {
			if _, deeper := pointerSlotHeld(held); deeper {
				r.fail("***T")
				return
			}
			if slot := r.slotFor(held); slot != nil {
				r.actions[e] = pointerSlotAction{kind: slotActionType, slot: slot}
			}
		}
		return
	}
	if r.isNilIdent(e) {
		if target, ok := r.contextTarget(len(r.stack) - 1); ok {
			if held, isSlot := pointerSlotHeld(target); isSlot {
				if slot := r.slotFor(held); slot != nil {
					r.actions[e] = pointerSlotAction{kind: slotActionNil, slot: slot}
				}
			}
		}
		return
	}
	if !hasType {
		return
	}
	held, isSlot := pointerSlotHeld(tv.Type)
	if !isSlot {
		return
	}
	if _, deeper := pointerSlotHeld(held); deeper {
		r.fail("***T")
		return
	}
	slot := r.slotFor(held)
	if slot == nil {
		return
	}
	if _, isParen := e.(*ast.ParenExpr); isParen {
		return
	}
	// Where the value goes decides what becomes of it.
	at, parent := r.valueParent(len(r.stack) - 1)
	if done, ok := r.actions[parent]; ok && done.kind != slotActionNil && done.kind != slotActionMultiAssign {
		// &*pp, rewritten as a whole. The other values of a multiple
		// assignment to *pp are rewritten as values are.
		return
	}
	switch p := parent.(type) {
	case *ast.StarExpr:
		if r.isAssignTarget(at - 1) {
			assign := r.stack[at-1].(*ast.AssignStmt)
			r.actions[assign] = pointerSlotAction{kind: slotActionAssign, slot: slot}
			r.actions[p] = pointerSlotAction{kind: slotActionSkip}
		} else if index, ok := r.multiAssignTarget(at - 1); ok {
			assign := r.stack[at-1].(*ast.AssignStmt)
			if !r.statementCanBecomeBlock(at - 1) {
				r.fail("*pp in a multiple assignment that cannot become a block")
				return
			}
			if _, ok := r.typeExpr(slot.held); !ok {
				r.fail("*pp in a multiple assignment cannot name %s", slot.held)
				return
			}
			if r.multiAssignSlots[assign] == nil {
				r.multiAssignSlots[assign] = map[int]*pointerSlot{}
			}
			r.multiAssignSlots[assign][index] = slot
			r.actions[assign] = pointerSlotAction{kind: slotActionMultiAssign}
			r.actions[p] = pointerSlotAction{kind: slotActionSkip}
		} else {
			r.actions[p] = pointerSlotAction{kind: slotActionDeref, slot: slot}
		}
	case *ast.BinaryExpr:
		if p.Op != token.EQL && p.Op != token.NEQ {
			r.fail("operator %s on **T", p.Op)
			return
		}
		side := 0
		other := p.Y
		if ast.Unparen(p.X) != e {
			side = 1
			other = p.X
		}
		if !r.isNilIdent(other) {
			r.fail("two **T values compared")
			return
		}
		r.actions[p] = pointerSlotAction{kind: slotActionNilCompare, slot: slot, slotSide: side}
		r.actions[ast.Unparen(other)] = pointerSlotAction{kind: slotActionSkip}
	default:
		target, known := r.contextTarget(len(r.stack) - 1)
		if !known {
			r.fail("a **T used as %T", parent)
			return
		}
		if types.IsInterface(target) {
			// &p converted to an interface keeps its Go meaning.
			if u, ok := e.(*ast.UnaryExpr); ok && u.Op == token.AND {
				r.actions[e] = pointerSlotAction{kind: slotActionSkip}
				r.skipSubtree(u.X)
				if id, ok := ast.Unparen(u.X).(*ast.Ident); ok {
					if v, ok := r.info.Uses[id].(*types.Var); ok {
						r.keptAddrVars[v] = true
					}
				}
				return
			}
			r.fail("a **T converted to %s", target)
			return
		}
		if _, ok := pointerSlotHeld(target); !ok {
			r.fail("a **T converted to %s", target)
			return
		}
	}
	r.analyzeSlotSource(e, slot)
}

// skipSubtree keeps the rewrite out of n.
func (r *pointerSlotRewriter) skipSubtree(n ast.Node) {
	ast.Inspect(n, func(c ast.Node) bool {
		if c != nil {
			r.actions[c] = pointerSlotAction{kind: slotActionSkip}
		}
		return true
	})
}

// analyzeSlotSource records how e, a **T value, is made, when it is made
// by & or new.
func (r *pointerSlotRewriter) analyzeSlotSource(e ast.Expr, slot *pointerSlot) {
	switch v := e.(type) {
	case *ast.UnaryExpr:
		if v.Op != token.AND {
			return
		}
		switch x := ast.Unparen(v.X).(type) {
		case *ast.Ident:
			if _, ok := r.info.Uses[x].(*types.Var); !ok {
				r.fail("& of %s", x.Name)
				return
			}
			if r.isPointerReceiver(x) {
				r.fail("& of a pointer receiver")
				return
			}
			if v := r.info.Uses[x].(*types.Var); v.Parent() != r.pkg.Scope() {
				r.slotVars[v] = true
			}
			r.actions[e] = pointerSlotAction{kind: slotActionAddrVar, slot: slot}
		case *ast.SelectorExpr:
			if sel := r.info.Selections[x]; sel == nil {
				// A package's variable, pkg.V.
				if _, ok := r.info.Uses[x.Sel].(*types.Var); !ok {
					r.fail("& of %s", x.Sel.Name)
					return
				}
				r.actions[e] = pointerSlotAction{kind: slotActionAddrVar, slot: slot}
				return
			} else if sel.Kind() != types.FieldVal {
				r.fail("& of a method")
				return
			} else if r.selectionThroughEmbeddedPointer(sel) {
				// &o.P for a P promoted through an embedded *Inner points at
				// the Inner o has now; the slot would follow o.Inner.
				r.fail("& of a field promoted through an embedded pointer")
				return
			}
			if r.isPointerReceiver(x.X) {
				// A method's pointer receiver is the struct, not its handle,
				// and passing it on passes a copy, whose pointer fields are
				// its own: the slot would rebind the copy's field.
				r.fail("a field of a pointer receiver")
				return
			}
			owner := r.typeOf(x.X)
			_, isPtr := owner.Underlying().(*types.Pointer)
			ownerType := owner
			if !isPtr {
				ownerType = types.NewPointer(owner)
			}
			if _, ok := r.typeExpr(ownerType); !ok {
				r.fail("the owner %s of a field cannot be named", owner)
				return
			}
			r.actions[e] = pointerSlotAction{kind: slotActionAddrField, slot: slot, ownerIsPointer: isPtr, ownerType: ownerType}
		case *ast.IndexExpr:
			indexed := r.typeOf(x.X)
			paramType := indexed
			switch u := indexed.Underlying().(type) {
			case *types.Slice:
			case *types.Array:
				paramType = types.NewPointer(indexed)
			case *types.Pointer:
				if _, ok := u.Elem().Underlying().(*types.Array); !ok {
					r.fail("& of an element of %s", indexed)
					return
				}
			default:
				r.fail("& of an element of %s", indexed)
				return
			}
			if _, ok := r.typeExpr(paramType); !ok {
				r.fail("%s cannot be named", indexed)
				return
			}
			indexType := r.typeOf(x.Index)
			if b, ok := indexType.(*types.Basic); ok && b.Info()&types.IsUntyped != 0 {
				indexType = types.Typ[types.Int]
			} else if _, ok := r.typeExpr(indexType); !ok {
				r.fail("an index of type %s", indexType)
				return
			}
			r.actions[e] = pointerSlotAction{kind: slotActionAddrIndex, slot: slot, indexedType: paramType, indexType: indexType}
		case *ast.StarExpr:
			// &*pp panics when pp is nil, which pp itself does not.
			r.fail("&*pp")
		case *ast.CompositeLit:
			// &map[K]V{...} points at a new variable holding the map.
			if _, ok := r.typeExpr(slot.held); !ok {
				r.fail("the map %s cannot be named", slot.held)
				return
			}
			r.actions[e] = pointerSlotAction{kind: slotActionAddrLit, slot: slot}
		default:
			r.fail("& of %T", x)
		}
	case *ast.CallExpr:
		if id, ok := ast.Unparen(v.Fun).(*ast.Ident); ok {
			if _, isBuiltin := r.info.Uses[id].(*types.Builtin); isBuiltin && id.Name == "new" {
				r.actions[e] = pointerSlotAction{kind: slotActionNew, slot: slot}
			}
		}
	}
}

// slottedMethodOfImportedInterface returns a method whose signature has a
// **T and whose name is the name of an exported method of an interface
// declared in a package the package imports, directly or not.
func (r *pointerSlotRewriter) slottedMethodOfImportedInterface(files []*ast.File) (string, bool) {
	slotted := map[string]bool{}
	for _, file := range files {
		for _, decl := range file.Decls {
			fn, ok := decl.(*ast.FuncDecl)
			if ok && fn.Recv != nil && ast.IsExported(fn.Name.Name) && r.subtreeHasSlotType(fn.Type) {
				slotted[fn.Name.Name] = true
			}
		}
	}
	if len(slotted) == 0 {
		return "", false
	}
	seen := map[*types.Package]bool{}
	var found string
	var visit func(p *types.Package)
	visit = func(p *types.Package) {
		if p == nil || seen[p] || found != "" {
			return
		}
		seen[p] = true
		scope := p.Scope()
		for _, name := range scope.Names() {
			tn, ok := scope.Lookup(name).(*types.TypeName)
			if !ok {
				continue
			}
			iface, ok := tn.Type().Underlying().(*types.Interface)
			if !ok {
				continue
			}
			for i := 0; i < iface.NumMethods(); i++ {
				if slotted[iface.Method(i).Name()] {
					found = iface.Method(i).Name()
					return
				}
			}
		}
		for _, imp := range p.Imports() {
			visit(imp)
		}
	}
	for _, imp := range r.pkg.Imports() {
		visit(imp)
	}
	return found, found != ""
}

// selectionThroughEmbeddedPointer reports whether sel reaches its field
// through an embedded field of pointer type.
func (r *pointerSlotRewriter) selectionThroughEmbeddedPointer(sel *types.Selection) bool {
	index := sel.Index()
	if len(index) < 2 {
		return false
	}
	t := sel.Recv()
	for _, i := range index[:len(index)-1] {
		if ptr, ok := t.Underlying().(*types.Pointer); ok {
			t = ptr.Elem()
		}
		st, ok := t.Underlying().(*types.Struct)
		if !ok || i >= st.NumFields() {
			return true
		}
		t = st.Field(i).Type()
		if _, ok := t.Underlying().(*types.Pointer); ok {
			return true
		}
	}
	return false
}

// isPointerReceiver reports whether e is the pointer receiver of the
// method it is in.
func (r *pointerSlotRewriter) isPointerReceiver(e ast.Expr) bool {
	id, ok := ast.Unparen(e).(*ast.Ident)
	if !ok {
		return false
	}
	obj := r.info.Uses[id]
	if obj == nil {
		return false
	}
	for i := len(r.stack) - 1; i >= 0; i-- {
		fn, ok := r.stack[i].(*ast.FuncDecl)
		if !ok {
			continue
		}
		if fn.Recv == nil || len(fn.Recv.List) == 0 || len(fn.Recv.List[0].Names) == 0 {
			return false
		}
		if _, isPtr := fn.Recv.List[0].Type.(*ast.StarExpr); !isPtr {
			return false
		}
		return r.info.Defs[fn.Recv.List[0].Names[0]] == obj
	}
	return false
}

// valueParent returns the first ancestor of stack[i] that is not a
// parenthesis, and its index.
func (r *pointerSlotRewriter) valueParent(i int) (int, ast.Node) {
	for j := i - 1; j >= 0; j-- {
		if _, ok := r.stack[j].(*ast.ParenExpr); !ok {
			return j, r.stack[j]
		}
	}
	return -1, nil
}

// isAssignTarget reports whether the node at stack[i+1] is the one target
// of the plain assignment at stack[i].
func (r *pointerSlotRewriter) isAssignTarget(i int) bool {
	if i < 0 {
		return false
	}
	assign, ok := r.stack[i].(*ast.AssignStmt)
	if !ok || assign.Tok != token.ASSIGN || len(assign.Lhs) != 1 || len(assign.Rhs) != 1 {
		return false
	}
	return assign.Lhs[0] == r.stack[i+1]
}

// multiAssignTarget returns the index of the node at stack[i+1] among the
// targets of the multiple assignment at stack[i], as *pp is in
// *pp, ok = <-ch.
func (r *pointerSlotRewriter) multiAssignTarget(i int) (int, bool) {
	if i < 0 {
		return 0, false
	}
	assign, ok := r.stack[i].(*ast.AssignStmt)
	if !ok || assign.Tok != token.ASSIGN || len(assign.Lhs) < 2 {
		return 0, false
	}
	for index, lhs := range assign.Lhs {
		if lhs == r.stack[i+1] {
			return index, true
		}
	}
	return 0, false
}

// statementCanBecomeBlock reports whether the statement at stack[i] stands
// in a list of statements, where a block can take its place, rather than
// as the init or post statement of an if, for or switch, or the
// communication of a select case.
func (r *pointerSlotRewriter) statementCanBecomeBlock(i int) bool {
	if i < 1 {
		return false
	}
	switch parent := r.stack[i-1].(type) {
	case *ast.BlockStmt, *ast.CaseClause, *ast.LabeledStmt:
		return true
	case *ast.CommClause:
		// A select case's receive, *pp, ok = <-ch, receives into
		// temporaries, and its body starts with the assignment from them.
		return parent.Comm != r.stack[i] || commReceiveAssign(r.stack[i])
	}
	return false
}

// commReceiveAssign reports whether n is a select case's receive that
// assigns, v, ok = <-ch, rather than declaring.
func commReceiveAssign(n ast.Node) bool {
	assign, ok := n.(*ast.AssignStmt)
	if !ok || assign.Tok != token.ASSIGN || len(assign.Rhs) != 1 {
		return false
	}
	recv, ok := ast.Unparen(assign.Rhs[0]).(*ast.UnaryExpr)
	return ok && recv.Op == token.ARROW
}

// contextTarget returns the type the value at stack[i] is converted to
// where it is used, and false when the use is not one it knows.
func (r *pointerSlotRewriter) contextTarget(i int) (types.Type, bool) {
	at, parent := r.valueParent(i)
	if at < 0 {
		return nil, false
	}
	// The child of parent on the path from stack[i].
	direct := r.stack[at+1]
	switch p := parent.(type) {
	case *ast.CallExpr:
		if direct == p.Fun {
			return nil, false
		}
		sig, ok := r.typeOf(p.Fun).Underlying().(*types.Signature)
		if !ok {
			// A conversion T(x).
			if tv, ok := r.info.Types[p.Fun]; ok && tv.IsType() {
				return tv.Type, true
			}
			return nil, false
		}
		for argIndex, arg := range p.Args {
			if arg != direct {
				continue
			}
			params := sig.Params()
			if sig.Variadic() && argIndex >= params.Len()-1 {
				last := params.At(params.Len() - 1).Type()
				if p.Ellipsis.IsValid() {
					return last, true
				}
				if s, ok := last.Underlying().(*types.Slice); ok {
					return s.Elem(), true
				}
				return last, true
			}
			if argIndex < params.Len() {
				return params.At(argIndex).Type(), true
			}
		}
		return nil, false
	case *ast.AssignStmt:
		for k, rhs := range p.Rhs {
			if rhs != direct {
				continue
			}
			if p.Tok == token.DEFINE {
				return r.typeOf(rhs), true
			}
			if len(p.Lhs) == len(p.Rhs) {
				if id, ok := ast.Unparen(p.Lhs[k]).(*ast.Ident); ok && id.Name == "_" {
					// _ = pp keeps pp's own type.
					return r.typeOf(rhs), true
				}
				return r.typeOf(p.Lhs[k]), true
			}
		}
		for _, lhs := range p.Lhs {
			if lhs == direct {
				return r.typeOf(lhs), true
			}
		}
		return nil, false
	case *ast.ValueSpec:
		for _, name := range p.Names {
			if name == direct {
				return r.typeOf(name), true
			}
		}
		for k, value := range p.Values {
			if value == direct && k < len(p.Names) {
				if obj := r.info.Defs[p.Names[k]]; obj != nil {
					return obj.Type(), true
				}
			}
		}
		return nil, false
	case *ast.ReturnStmt:
		if len(r.funcs) == 0 || r.funcs[len(r.funcs)-1] == nil {
			return nil, false
		}
		results := r.funcs[len(r.funcs)-1].Results()
		for k, result := range p.Results {
			if result == direct && k < results.Len() && len(p.Results) == results.Len() {
				return results.At(k).Type(), true
			}
		}
		return nil, false
	case *ast.KeyValueExpr:
		if at < 1 {
			return nil, false
		}
		lit, ok := r.stack[at-1].(*ast.CompositeLit)
		if !ok {
			return nil, false
		}
		return r.compositeElemTarget(lit, p, direct == p.Key)
	case *ast.CompositeLit:
		for k, elt := range p.Elts {
			if elt != direct {
				continue
			}
			switch u := r.typeOf(p).Underlying().(type) {
			case *types.Struct:
				if k < u.NumFields() {
					return u.Field(k).Type(), true
				}
			case *types.Slice:
				return u.Elem(), true
			case *types.Array:
				return u.Elem(), true
			}
		}
		return nil, false
	case *ast.SendStmt:
		if direct == p.Value {
			if ch, ok := r.typeOf(p.Chan).Underlying().(*types.Chan); ok {
				return ch.Elem(), true
			}
		}
		return nil, false
	case *ast.BinaryExpr:
		if direct == p.X {
			return r.typeOf(p.Y), true
		}
		return r.typeOf(p.X), true
	case *ast.RangeStmt:
		if direct == p.Key || direct == p.Value {
			return r.typeOf(direct.(ast.Expr)), true
		}
		return nil, false
	default:
		return nil, false
	}
}

func (r *pointerSlotRewriter) compositeElemTarget(lit *ast.CompositeLit, kv *ast.KeyValueExpr, isKey bool) (types.Type, bool) {
	switch u := r.typeOf(lit).Underlying().(type) {
	case *types.Struct:
		if isKey {
			return nil, false
		}
		name, ok := kv.Key.(*ast.Ident)
		if !ok {
			return nil, false
		}
		for k := 0; k < u.NumFields(); k++ {
			if u.Field(k).Name() == name.Name {
				return u.Field(k).Type(), true
			}
		}
	case *types.Map:
		if isKey {
			return u.Key(), true
		}
		return u.Elem(), true
	case *types.Slice:
		if !isKey {
			return u.Elem(), true
		}
	case *types.Array:
		if !isKey {
			return u.Elem(), true
		}
	}
	return nil, false
}

// apply rewrites file by the recorded actions, children before parents.
func (r *pointerSlotRewriter) apply(file *ast.File) {
	astutil.Apply(file, nil, func(c *astutil.Cursor) bool {
		if r.err != nil {
			return false
		}
		n := c.Node()
		if clause, ok := n.(*ast.CommClause); ok {
			if first, ok := r.commPrefix[clause]; ok {
				clause.Body = append([]ast.Stmt{first}, clause.Body...)
			}
			return true
		}
		action, ok := r.actions[n]
		if !ok || action.kind == slotActionSkip {
			return true
		}
		if assign, ok := n.(*ast.AssignStmt); ok && (action.kind == slotActionAssign || action.kind == slotActionMultiAssign) {
			if clause, ok := c.Parent().(*ast.CommClause); ok && clause.Comm == n {
				// case *pp, ok = <-ch: receive into temporaries, and
				// assign the targets from them first thing in the body,
				// as Go assigns them once the case is chosen.
				names := make([]ast.Expr, len(assign.Lhs))
				values := make([]ast.Expr, len(assign.Lhs))
				for i := range assign.Lhs {
					name := r.tempName("r")
					names[i] = ast.NewIdent(name)
					values[i] = ast.NewIdent(name)
					// The receive's ok is a bool once it is in a
					// temporary: a target of a defined bool type,
					// var ok Ready, takes it converted.
					if i == 1 {
						if target := r.typeOf(assign.Lhs[1]); target != nil && !isBlankIdentExpr(assign.Lhs[1]) && !types.Identical(target, types.Typ[types.Bool]) {
							if conversion, ok := r.typeExpr(target); ok {
								values[i] = &ast.CallExpr{Fun: conversion, Args: []ast.Expr{values[i]}}
							}
						}
					}
				}
				fromTemps := &ast.AssignStmt{Lhs: assign.Lhs, Tok: token.ASSIGN, Rhs: values}
				if slots, ok := r.multiAssignSlots[assign]; ok {
					r.multiAssignSlots[fromTemps] = slots
				}
				first, _ := r.rewriteNode(fromTemps, action).(ast.Stmt)
				if first == nil {
					r.fail("a select case's receive into *pp")
					return false
				}
				r.commPrefix[clause] = first
				c.Replace(&ast.AssignStmt{Lhs: names, Tok: token.DEFINE, Rhs: assign.Rhs})
				return true
			}
		}
		if replacement := r.rewriteNode(n, action); replacement != nil {
			c.Replace(replacement)
		}
		return true
	})
}

func (r *pointerSlotRewriter) tempName(base string) string {
	for {
		r.nextVar++
		name := "__slot_" + base + strconv.Itoa(r.nextVar)
		if !r.sourceNames[name] {
			return name
		}
	}
}

func (r *pointerSlotRewriter) rewriteNode(n ast.Node, action pointerSlotAction) ast.Node {
	slot := action.slot
	switch action.kind {
	case slotActionType:
		return ast.NewIdent(slot.name)
	case slotActionNil:
		return &ast.CompositeLit{Type: ast.NewIdent(slot.name)}
	case slotActionDeref:
		star := n.(*ast.StarExpr)
		return &ast.CallExpr{Fun: &ast.SelectorExpr{X: star.X, Sel: ast.NewIdent(pointerSlotGet)}}
	case slotActionAssign:
		assign := n.(*ast.AssignStmt)
		star, ok := ast.Unparen(assign.Lhs[0]).(*ast.StarExpr)
		if !ok {
			r.fail("*pp = v without *pp")
			return nil
		}
		return &ast.ExprStmt{X: &ast.CallExpr{
			Fun:  &ast.SelectorExpr{X: star.X, Sel: ast.NewIdent(pointerSlotSet)},
			Args: []ast.Expr{assign.Rhs[0]},
		}}
	case slotActionMultiAssign:
		return r.multiAssignBlock(n.(*ast.AssignStmt))
	case slotActionNilCompare:
		bin := n.(*ast.BinaryExpr)
		side := bin.X
		if action.slotSide == 1 {
			side = bin.Y
		}
		compare := &ast.BinaryExpr{X: &ast.SelectorExpr{X: side, Sel: ast.NewIdent(pointerSlotGet)}, Op: bin.Op, Y: ast.NewIdent("nil")}
		// The comparison keeps its bool type, which a target it is the
		// key of, byNil[q == nil], is captured with.
		if tv, ok := r.info.Types[bin]; ok {
			r.info.Types[compare] = tv
		}
		return compare
	case slotActionAddrVar:
		x := ast.Unparen(n.(*ast.UnaryExpr).X)
		return r.slotLiteral(slot, func() ast.Expr { return x }, func() ast.Expr { return x })
	case slotActionAddrField:
		sel := ast.Unparen(n.(*ast.UnaryExpr).X).(*ast.SelectorExpr)
		owner := r.tempName("o")
		ownerArg := ast.Unparen(sel.X)
		if !action.ownerIsPointer {
			if star, ok := ast.Unparen(sel.X).(*ast.StarExpr); ok {
				ownerArg = star.X
			} else {
				ownerArg = &ast.UnaryExpr{Op: token.AND, X: sel.X}
			}
		}
		ownerType, _ := r.typeExpr(action.ownerType)
		field := func() ast.Expr { return &ast.SelectorExpr{X: ast.NewIdent(owner), Sel: ast.NewIdent(sel.Sel.Name)} }
		return r.slotConstructor(slot, []*ast.Field{{Names: []*ast.Ident{ast.NewIdent(owner)}, Type: ownerType}}, []ast.Expr{ownerArg}, field)
	case slotActionAddrIndex:
		index := ast.Unparen(n.(*ast.UnaryExpr).X).(*ast.IndexExpr)
		seq := r.tempName("s")
		idx := r.tempName("i")
		seqArg := index.X
		if _, isArray := action.indexedType.(*types.Pointer); isArray {
			if _, already := r.typeOf(index.X).Underlying().(*types.Pointer); !already {
				seqArg = &ast.UnaryExpr{Op: token.AND, X: index.X}
			}
		}
		seqType, _ := r.typeExpr(action.indexedType)
		idxType, _ := r.typeExpr(action.indexType)
		elem := func() ast.Expr { return &ast.IndexExpr{X: ast.NewIdent(seq), Index: ast.NewIdent(idx)} }
		return r.slotConstructor(slot, []*ast.Field{
			{Names: []*ast.Ident{ast.NewIdent(seq)}, Type: seqType},
			{Names: []*ast.Ident{ast.NewIdent(idx)}, Type: idxType},
		}, []ast.Expr{seqArg, index.Index}, elem)
	case slotActionNew:
		p := r.tempName("p")
		heldType, _ := r.typeExpr(slot.held)
		lit := r.slotLiteral(slot, func() ast.Expr { return ast.NewIdent(p) }, func() ast.Expr { return ast.NewIdent(p) })
		body := []ast.Stmt{
			&ast.DeclStmt{Decl: &ast.GenDecl{Tok: token.VAR, Specs: []ast.Spec{&ast.ValueSpec{Names: []*ast.Ident{ast.NewIdent(p)}, Type: heldType}}}},
			&ast.ReturnStmt{Results: []ast.Expr{lit}},
		}
		return &ast.CallExpr{Fun: &ast.FuncLit{
			Type: &ast.FuncType{Params: &ast.FieldList{}, Results: &ast.FieldList{List: []*ast.Field{{Type: ast.NewIdent(slot.name)}}}},
			Body: &ast.BlockStmt{List: body},
		}}
	case slotActionAddrLit:
		// &M{...} is the slot of a new variable the literal starts in.
		p := r.tempName("p")
		heldType, _ := r.typeExpr(slot.held)
		value := ast.Unparen(n.(*ast.UnaryExpr).X)
		lit := r.slotLiteral(slot, func() ast.Expr { return ast.NewIdent(p) }, func() ast.Expr { return ast.NewIdent(p) })
		body := []ast.Stmt{
			&ast.DeclStmt{Decl: &ast.GenDecl{Tok: token.VAR, Specs: []ast.Spec{&ast.ValueSpec{Names: []*ast.Ident{ast.NewIdent(p)}, Type: heldType, Values: []ast.Expr{value}}}}},
			&ast.ReturnStmt{Results: []ast.Expr{lit}},
		}
		return &ast.CallExpr{Fun: &ast.FuncLit{
			Type: &ast.FuncType{Params: &ast.FieldList{}, Results: &ast.FieldList{List: []*ast.Field{{Type: ast.NewIdent(slot.name)}}}},
			Body: &ast.BlockStmt{List: body},
		}}
	}
	return nil
}

// multiAssignBlock writes the multiple assignment assign, some of whose
// targets are *pp, as a block that keeps gc's order. Each target is a
// variable of its type in the assignment itself, so the values are all
// evaluated before any target is written. The operands of the targets
// that call or receive, *g() and a[f()], are read before the values, in
// order; the plain ones, a slot's pointer pp and the k of m[k], are read
// after the values, as gc reads a variable after the calls of a statement,
// and before the first write. The targets are then written from those
// variables left to right, a slot by its set, so *p, m = a, b with p == &m
// leaves m holding b, and *tail, tail = n, &n.next sets the old tail:
//
//	{
//		var __slot_v1 M
//		var __slot_v2 bool
//		__slot_v1, __slot_v2 = <-ch
//		__slot_s3 := pp
//		__slot_s3.set(__slot_v1)
//		ok = __slot_v2
//	}
func (r *pointerSlotRewriter) multiAssignBlock(assign *ast.AssignStmt) ast.Stmt {
	slots := r.multiAssignSlots[assign]
	var before, decls, after, writes []ast.Stmt
	lhs := make([]ast.Expr, len(assign.Lhs))
	copy(lhs, assign.Lhs)
	for index, target := range assign.Lhs {
		if id, ok := ast.Unparen(target).(*ast.Ident); ok && id.Name == "_" {
			continue
		}
		value := r.tempName("v")
		slot, isSlot := slots[index]
		var valueType types.Type
		if isSlot {
			star, ok := ast.Unparen(target).(*ast.StarExpr)
			if !ok {
				r.fail("*pp, ok = v without *pp")
				return nil
			}
			valueType = slot.held
			pointer := r.tempName("s")
			after = append(after, &ast.AssignStmt{Lhs: []ast.Expr{ast.NewIdent(pointer)}, Tok: token.DEFINE, Rhs: []ast.Expr{r.stageCalls(star.X, &before)}})
			writes = append(writes, &ast.ExprStmt{X: &ast.CallExpr{
				Fun:  &ast.SelectorExpr{X: ast.NewIdent(pointer), Sel: ast.NewIdent(pointerSlotSet)},
				Args: []ast.Expr{ast.NewIdent(value)},
			}})
		} else {
			valueType = r.typeOf(target)
			captured, early, late, ok := r.captureAssignTarget(target)
			if !ok {
				return nil
			}
			before = append(before, early...)
			after = append(after, late...)
			writes = append(writes, &ast.AssignStmt{Lhs: []ast.Expr{captured}, Tok: token.ASSIGN, Rhs: []ast.Expr{ast.NewIdent(value)}})
		}
		typeExpr, ok := r.typeExpr(valueType)
		if !ok {
			r.fail("a target of a multiple assignment with *pp cannot name %s", valueType)
			return nil
		}
		decls = append(decls, &ast.DeclStmt{Decl: &ast.GenDecl{Tok: token.VAR, Specs: []ast.Spec{&ast.ValueSpec{Names: []*ast.Ident{ast.NewIdent(value)}, Type: typeExpr}}}})
		lhs[index] = ast.NewIdent(value)
	}
	list := append(append(before, decls...), &ast.AssignStmt{Lhs: lhs, Tok: token.ASSIGN, Rhs: assign.Rhs})
	list = append(append(list, after...), writes...)
	return &ast.BlockStmt{List: list}
}

// stageCalls returns e with each call and receive in it replaced, in Go's
// order, by a variable that a statement added to early reads it into: k +
// f() becomes k + __c after __c := f(), so k is still read where e is,
// after f() runs. A conversion is not a call. && and || are staged whole,
// as gc evaluates them where they are, as are a type assertion gc copies
// out, v.(int), a slice expression s[:], a composite literal such as
// map[int][]int{0: s}, and a conversion that makes a value of its own,
// []byte(s). Of another literal, &T{...} too, only an element it boxes into
// an interface, k in [1]any{k}, is staged whole, as is the key a map[any]
// index boxes, k in m[k].
func (r *pointerSlotRewriter) stageCalls(e ast.Expr, early *[]ast.Stmt) ast.Expr {
	if !r.callsOrReceives(e) {
		return e
	}
	stage := func(x ast.Expr) ast.Expr {
		name := r.tempName("c")
		// i == 0 && j == 0 is an untyped bool that takes the type of
		// where it is used, a key of a map[Flag]int: := would make the
		// temporary a bool, so it is declared with that type.
		if t := r.typeOf(x); t != nil && untypedBoolExpr(x) && !types.Identical(t, types.Typ[types.Bool]) && !types.Identical(t, types.Typ[types.UntypedBool]) {
			if typ, ok := r.typeExpr(t); ok {
				*early = append(*early, &ast.DeclStmt{Decl: &ast.GenDecl{Tok: token.VAR, Specs: []ast.Spec{&ast.ValueSpec{Names: []*ast.Ident{ast.NewIdent(name)}, Type: typ, Values: []ast.Expr{x}}}}})
				return ast.NewIdent(name)
			}
		}
		*early = append(*early, &ast.AssignStmt{Lhs: []ast.Expr{ast.NewIdent(name)}, Tok: token.DEFINE, Rhs: []ast.Expr{x}})
		return ast.NewIdent(name)
	}
	switch t := e.(type) {
	case *ast.ParenExpr:
		return &ast.ParenExpr{X: r.stageCalls(t.X, early)}
	case *ast.BinaryExpr:
		if t.Op == token.LAND || t.Op == token.LOR {
			return stage(t)
		}
		x := r.stageCalls(t.X, early)
		return &ast.BinaryExpr{X: x, Op: t.Op, Y: r.stageCalls(t.Y, early)}
	case *ast.UnaryExpr:
		// &S{s, f()} is staged as its literal is: gc runs f() first and
		// reads s where the literal is made.
		if t.Op == token.ARROW {
			return stage(t)
		}
		return &ast.UnaryExpr{Op: t.Op, X: r.stageCalls(t.X, early)}
	case *ast.IndexExpr:
		x := r.stageCalls(t.X, early)
		if r.mapIndexBoxesKey(t) {
			// m[k] of a map[any]int: gc boxes k where the index is, as
			// it does a call, so the lookup finds what k held first.
			return &ast.IndexExpr{X: x, Index: stage(t.Index)}
		}
		return &ast.IndexExpr{X: x, Index: r.stageCalls(t.Index, early)}
	case *ast.SelectorExpr:
		if selection := r.info.Selections[t]; selection != nil && selection.Kind() == types.FieldVal {
			return &ast.SelectorExpr{X: r.stageCalls(t.X, early), Sel: t.Sel}
		}
	case *ast.StarExpr:
		return &ast.StarExpr{X: r.stageCalls(t.X, early)}
	case *ast.TypeAssertExpr:
		if !r.assertionCopiedInPlace(t) {
			return &ast.TypeAssertExpr{X: r.stageCalls(t.X, early), Type: t.Type}
		}
	case *ast.CallExpr:
		if r.isSlotGet(t) {
			return e
		}
		if tv, ok := r.info.Types[ast.Unparen(t.Fun)]; ok && tv.IsType() && len(t.Args) == 1 && !r.conversionCopies(t) {
			return &ast.CallExpr{Fun: t.Fun, Args: []ast.Expr{r.stageCalls(t.Args[0], early)}}
		}
	case *ast.CompositeLit:
		if !r.isMapLiteral(t) {
			// [1][]int{s}: gc makes the literal where it is used, from
			// what s holds then; only its calls run first.
			elts := make([]ast.Expr, len(t.Elts))
			for i, elt := range t.Elts {
				if r.literalElemBoxed(t, i) {
					// [1]any{k}: gc boxes k where the literal is, as it
					// does a call, so the box holds what k held first.
					if kv, ok := elt.(*ast.KeyValueExpr); ok {
						elts[i] = &ast.KeyValueExpr{Key: kv.Key, Value: stage(kv.Value)}
					} else {
						elts[i] = stage(elt)
					}
					continue
				}
				if kv, ok := elt.(*ast.KeyValueExpr); ok {
					elts[i] = &ast.KeyValueExpr{Key: kv.Key, Value: r.stageCalls(kv.Value, early)}
				} else {
					elts[i] = r.stageCalls(elt, early)
				}
			}
			return &ast.CompositeLit{Type: t.Type, Elts: elts}
		}
	}
	return stage(e)
}

// untypedBoolExpr reports whether e is a comparison, an && or ||, or a !,
// whose value is an untyped bool until where it is used gives it a type.
func untypedBoolExpr(e ast.Expr) bool {
	switch t := ast.Unparen(e).(type) {
	case *ast.BinaryExpr:
		switch t.Op {
		case token.LAND, token.LOR, token.EQL, token.NEQ, token.LSS, token.LEQ, token.GTR, token.GEQ:
			return true
		}
	case *ast.UnaryExpr:
		return t.Op == token.NOT && untypedBoolExpr(t.X)
	}
	return false
}

// isSlotGet reports whether call is p.get(), the read of *p the slot
// rewrite writes for a pointer slot p: it reads a variable and calls
// nothing of the program's.
func (r *pointerSlotRewriter) isSlotGet(call *ast.CallExpr) bool {
	sel, ok := ast.Unparen(call.Fun).(*ast.SelectorExpr)
	if !ok || sel.Sel.Name != pointerSlotGet || len(call.Args) != 0 {
		return false
	}
	// A get the rewrite has just written has no type yet.
	if _, typed := r.info.Types[call]; !typed {
		return true
	}
	if t := r.typeOf(sel.X); t != nil {
		named, ok := types.Unalias(t).(*types.Named)
		return ok && strings.HasPrefix(named.Obj().Name(), pointerSlotTypePrefix)
	}
	return false
}

// mapIndexBoxesKey reports whether e, an index into a map with interface
// keys, boxes a key that is not a constant, nil, an interface or one
// pointer: gc boxes it where the index is, as it does a call, so m[k]
// looks up what k held before the statement's calls ran.
func (r *pointerSlotRewriter) mapIndexBoxesKey(e *ast.IndexExpr) bool {
	mapType := r.typeOf(e.X)
	if mapType == nil {
		return false
	}
	m, ok := types.Unalias(mapType).Underlying().(*types.Map)
	if !ok {
		return false
	}
	if tv, ok := r.info.Types[e.Index]; ok && (tv.Value != nil || tv.IsNil()) {
		return false
	}
	return conversionCopiesValue(m.Key(), r.typeOf(e.Index))
}

// literalElemBoxed reports whether the non-map literal lit puts its i-th
// element, a value that is not a constant, nil, an interface or one
// pointer, into an interface: gc boxes it where the literal is, as it does
// a call, so [1]any{k} and struct{ K any }{k} hold what k held before the
// statement's calls ran.
func (r *pointerSlotRewriter) literalElemBoxed(lit *ast.CompositeLit, i int) bool {
	litType := r.typeOf(lit)
	if litType == nil {
		return false
	}
	value := lit.Elts[i]
	var target types.Type
	if kv, ok := value.(*ast.KeyValueExpr); ok {
		value = kv.Value
		target, _ = r.compositeElemTarget(lit, kv, false)
	} else {
		switch u := types.Unalias(litType).Underlying().(type) {
		case *types.Struct:
			if i < u.NumFields() {
				target = u.Field(i).Type()
			}
		case *types.Slice:
			target = u.Elem()
		case *types.Array:
			target = u.Elem()
		}
	}
	if target == nil {
		return false
	}
	if tv, ok := r.info.Types[value]; ok && (tv.Value != nil || tv.IsNil()) {
		return false
	}
	return conversionCopiesValue(target, r.typeOf(value))
}

// isMapLiteral reports whether lit is a map literal, which gc makes where
// it is, as it does a call.
func (r *pointerSlotRewriter) isMapLiteral(lit *ast.CompositeLit) bool {
	t := r.typeOf(lit)
	if t == nil {
		return false
	}
	_, isMap := types.Unalias(t).Underlying().(*types.Map)
	return isMap
}

// hasUntypedShift reports whether e has a shift in it, 1 << n, whose
// untyped constant operand takes the type of where e is used.
func hasUntypedShift(e ast.Expr) bool {
	found := false
	ast.Inspect(e, func(n ast.Node) bool {
		if b, ok := n.(*ast.BinaryExpr); ok && (b.Op == token.SHL || b.Op == token.SHR) {
			found = true
		}
		return !found
	})
	return found
}

// callsOrReceives reports whether e has in it something gc evaluates
// where it is, among the statement's calls, rather than after them as it
// reads a variable: a call, a receive, an && or a ||, a slice expression,
// a composite literal, which gc makes where it is, a conversion that makes
// a value of its own, []byte(s), or a type
// assertion it copies out, one to a type that is not one pointer. Any other
// conversion is not a call.
func (r *pointerSlotRewriter) callsOrReceives(e ast.Expr) bool {
	found := false
	ast.Inspect(e, func(n ast.Node) bool {
		switch n := n.(type) {
		case *ast.FuncLit:
			return false
		case *ast.CallExpr:
			if r.isSlotGet(n) {
				return true
			}
			if tv, ok := r.info.Types[ast.Unparen(n.Fun)]; !ok || !tv.IsType() || r.conversionCopies(n) {
				found = true
			}
		case *ast.UnaryExpr:
			if n.Op == token.ARROW {
				found = true
			}
		case *ast.BinaryExpr:
			if n.Op == token.LAND || n.Op == token.LOR {
				found = true
			}
		case *ast.SliceExpr:
			found = true
		case *ast.IndexExpr:
			if r.mapIndexBoxesKey(n) {
				found = true
			}
		case *ast.CompositeLit:
			if r.isMapLiteral(n) {
				found = true
			}
			for i := range n.Elts {
				if !found && r.literalElemBoxed(n, i) {
					found = true
				}
			}
		case *ast.TypeAssertExpr:
			if r.assertionCopiedInPlace(n) {
				found = true
			}
		}
		return !found
	})
	return found
}

// conversionCopies reports whether the conversion call copies its operand
// into a value of its own, which gc does where the conversion is, as it
// does a call: []byte(s), string(b), and any(k) of a value that is not one
// pointer. S(s) between slice types, or int(x), copies nothing.
func (r *pointerSlotRewriter) conversionCopies(call *ast.CallExpr) bool {
	if len(call.Args) != 1 {
		return false
	}
	return conversionCopiesValue(r.typeOf(call), r.typeOf(call.Args[0]))
}

// conversionCopiesValue reports whether converting a value of type from to
// type to copies it, as conversionCopies says.
func conversionCopiesValue(to, from types.Type) bool {
	if to == nil || from == nil {
		return false
	}
	if types.IsInterface(to) {
		return !types.IsInterface(from) && !pointerShapedType(from)
	}
	isString := func(t types.Type) bool {
		basic, ok := t.Underlying().(*types.Basic)
		return ok && basic.Info()&types.IsString != 0
	}
	_, toSlice := to.Underlying().(*types.Slice)
	_, fromSlice := from.Underlying().(*types.Slice)
	return (toSlice && isString(from)) || (fromSlice && isString(to))
}

// assertionCopiedInPlace reports whether gc evaluates the type assertion e
// where it is, into a temporary, as it does a call: v.(int) is, while
// v.(*T), whose value is one pointer, is read where it is used.
func (r *pointerSlotRewriter) assertionCopiedInPlace(e *ast.TypeAssertExpr) bool {
	if e.Type == nil {
		return false
	}
	t := r.typeOf(e)
	return t != nil && !pointerShapedType(t)
}

// pointerShapedType reports whether a value of t is one pointer, which gc
// keeps in an interface as it is.
func pointerShapedType(t types.Type) bool {
	switch u := types.Unalias(t).Underlying().(type) {
	case *types.Pointer, *types.Map, *types.Chan, *types.Signature:
		return true
	case *types.Basic:
		return u.Kind() == types.UnsafePointer
	case *types.Struct:
		return u.NumFields() == 1 && pointerShapedType(u.Field(0).Type())
	case *types.Array:
		return u.Len() == 1 && pointerShapedType(u.Elem())
	}
	return false
}

// captureAssignTarget returns target, an assignment's destination, written
// through variables that hold its operands, and the statements that read
// them: early, for the calls and receives in the operands, which run
// before the assignment's values, and late, for the operands themselves,
// read after them from the staged calls, so k + f() reads k after the
// values and f() before. m[k] becomes __o[__i] after __o := m and __i := k, and *q becomes
// *__o after __o := q. As gc does, an array element or a struct field is
// kept as a place whose own operands are captured, a[i][j] becomes
// a[__i][__j] and s.in.f stays s.in.f, so the bounds check of a[i] runs at
// the write, after the writes to its left, and is not an &a[i] taken
// before them. A pointer the place goes through is captured, p.in.f
// becomes __o.in.f after __o := p, and followed at the write too.
func (r *pointerSlotRewriter) captureAssignTarget(target ast.Expr) (ast.Expr, []ast.Stmt, []ast.Stmt, bool) {
	var early, late []ast.Stmt
	capture := func(e ast.Expr) (ast.Expr, bool) {
		tv, ok := r.info.Types[e]
		if !ok || tv.Type == nil {
			r.fail("a target's operand has no type")
			return nil, false
		}
		name := r.tempName("o")
		if tv.Value == nil && (tv.IsNil() || hasUntypedShift(e)) {
			// m[nil] and m[1 << n] take the key's type, which := would
			// not give them.
			typeExpr, ok := r.typeExpr(tv.Type)
			if !ok {
				r.fail("a target's operand cannot name %s", tv.Type)
				return nil, false
			}
			late = append(late, &ast.DeclStmt{Decl: &ast.GenDecl{Tok: token.VAR, Specs: []ast.Spec{&ast.ValueSpec{Names: []*ast.Ident{ast.NewIdent(name)}, Type: typeExpr, Values: []ast.Expr{r.stageCalls(e, &early)}}}}})
			return ast.NewIdent(name), true
		}
		if tv.Value == nil {
			// The operand's own type: name := operand, its calls staged
			// before the values and the rest read after them.
			late = append(late, &ast.AssignStmt{Lhs: []ast.Expr{ast.NewIdent(name)}, Tok: token.DEFINE, Rhs: []ast.Expr{r.stageCalls(e, &early)}})
			return ast.NewIdent(name), true
		}
		// A constant takes the type it has where it is used, a map's key
		// type say, which := would not give it.
		typeExpr, ok := r.typeExpr(tv.Type)
		if !ok {
			r.fail("a target's operand cannot name %s", tv.Type)
			return nil, false
		}
		late = append(late, &ast.DeclStmt{Decl: &ast.GenDecl{Tok: token.VAR, Specs: []ast.Spec{&ast.ValueSpec{Names: []*ast.Ident{ast.NewIdent(name)}, Type: typeExpr, Values: []ast.Expr{e}}}}})
		return ast.NewIdent(name), true
	}
	var place func(ast.Expr) (ast.Expr, bool)
	place = func(e ast.Expr) (ast.Expr, bool) {
		switch t := ast.Unparen(e).(type) {
		case *ast.Ident:
			return t, true
		case *ast.IndexExpr:
			var owner ast.Expr
			var ok bool
			if _, isArray := types.Unalias(r.typeOf(t.X)).Underlying().(*types.Array); isArray {
				owner, ok = place(t.X)
			} else {
				owner, ok = capture(t.X)
			}
			if !ok {
				return nil, false
			}
			var index ast.Expr
			m, isMap := types.Unalias(r.typeOf(t.X)).Underlying().(*types.Map)
			indexInfo := r.info.Types[t.Index]
			if isMap && (conversionCopiesValue(m.Key(), indexInfo.Type) || (indexInfo.Value == nil && (indexInfo.IsNil() || hasUntypedShift(t.Index)))) {
				// The key as the map's key type: m[k] of a map[any]V boxes
				// k where it is, as any(k) does, and m[nil] and m[1 << n]
				// take the key's type, read after the values.
				name := r.tempName("o")
				keyType, ok := r.typeExpr(m.Key())
				if !ok {
					r.fail("a target's map key cannot name %s", m.Key())
					return nil, false
				}
				decl := &ast.DeclStmt{Decl: &ast.GenDecl{Tok: token.VAR, Specs: []ast.Spec{&ast.ValueSpec{Names: []*ast.Ident{ast.NewIdent(name)}, Type: keyType, Values: []ast.Expr{t.Index}}}}}
				if conversionCopiesValue(m.Key(), indexInfo.Type) {
					early = append(early, decl)
				} else {
					decl.Decl.(*ast.GenDecl).Specs[0].(*ast.ValueSpec).Values[0] = r.stageCalls(t.Index, &early)
					late = append(late, decl)
				}
				index = ast.NewIdent(name)
			} else if index, ok = capture(t.Index); !ok {
				return nil, false
			}
			return &ast.IndexExpr{X: owner, Index: index}, true
		case *ast.SelectorExpr:
			if selection := r.info.Selections[t]; selection == nil || r.selectionThroughEmbeddedPointer(selection) {
				// A field promoted through an embedded pointer is reached
				// through that pointer when it is written, after a slot set.
				r.fail("a target of a multiple assignment with *pp is a field promoted through an embedded pointer")
				return nil, false
			}
			var owner ast.Expr
			var ok bool
			if _, isPointer := types.Unalias(r.typeOf(t.X)).Underlying().(*types.Pointer); isPointer {
				owner, ok = capture(t.X)
			} else {
				owner, ok = place(t.X)
			}
			if !ok {
				return nil, false
			}
			return &ast.SelectorExpr{X: owner, Sel: ast.NewIdent(t.Sel.Name)}, true
		case *ast.StarExpr:
			pointer, ok := capture(t.X)
			if !ok {
				return nil, false
			}
			return &ast.StarExpr{X: pointer}, true
		}
		r.fail("a target of a multiple assignment with *pp is a %T", e)
		return nil, false
	}
	if id, ok := ast.Unparen(target).(*ast.Ident); ok {
		return id, nil, nil, true
	}
	captured, ok := place(target)
	if !ok {
		return nil, nil, nil, false
	}
	return captured, early, late, true
}

// slotLiteral is the slot whose functions read target() and assign it.
func (r *pointerSlotRewriter) slotLiteral(slot *pointerSlot, read, write func() ast.Expr) ast.Expr {
	heldType := func() ast.Expr {
		t, _ := r.typeExpr(slot.held)
		return t
	}
	value := r.tempName("v")
	get := &ast.FuncLit{
		Type: &ast.FuncType{Params: &ast.FieldList{}, Results: &ast.FieldList{List: []*ast.Field{{Type: heldType()}}}},
		Body: &ast.BlockStmt{List: []ast.Stmt{&ast.ReturnStmt{Results: []ast.Expr{read()}}}},
	}
	set := &ast.FuncLit{
		Type: &ast.FuncType{Params: &ast.FieldList{List: []*ast.Field{{Names: []*ast.Ident{ast.NewIdent(value)}, Type: heldType()}}}},
		Body: &ast.BlockStmt{List: []ast.Stmt{&ast.AssignStmt{Lhs: []ast.Expr{write()}, Tok: token.ASSIGN, Rhs: []ast.Expr{ast.NewIdent(value)}}}},
	}
	return &ast.CompositeLit{Type: ast.NewIdent(slot.name), Elts: []ast.Expr{
		&ast.KeyValueExpr{Key: ast.NewIdent(pointerSlotGet), Value: get},
		&ast.KeyValueExpr{Key: ast.NewIdent(pointerSlotSet), Value: set},
	}}
}

// slotConstructor calls a function of params with args that returns the
// slot of target(): the arguments are evaluated once, where the & was.
func (r *pointerSlotRewriter) slotConstructor(slot *pointerSlot, params []*ast.Field, args []ast.Expr, target func() ast.Expr) ast.Expr {
	lit := r.slotLiteral(slot, target, target)
	return &ast.CallExpr{
		Fun: &ast.FuncLit{
			Type: &ast.FuncType{Params: &ast.FieldList{List: params}, Results: &ast.FieldList{List: []*ast.Field{{Type: ast.NewIdent(slot.name)}}}},
			Body: &ast.BlockStmt{List: []ast.Stmt{&ast.ReturnStmt{Results: []ast.Expr{lit}}}},
		},
		Args: args,
	}
}

// slotDecls declares the slot types, in name order.
func (r *pointerSlotRewriter) slotDecls() []ast.Decl {
	names := make([]string, 0, len(r.slots))
	for name := range r.slots {
		names = append(names, name)
	}
	sort.Strings(names)
	decls := make([]ast.Decl, 0, len(names))
	for _, name := range names {
		slot := r.slots[name]
		getType, _ := r.typeExpr(slot.held)
		setType, _ := r.typeExpr(slot.held)
		fields := []*ast.Field{
			{Names: []*ast.Ident{ast.NewIdent(pointerSlotGet)}, Type: &ast.FuncType{Params: &ast.FieldList{}, Results: &ast.FieldList{List: []*ast.Field{{Type: getType}}}}},
			{Names: []*ast.Ident{ast.NewIdent(pointerSlotSet)}, Type: &ast.FuncType{Params: &ast.FieldList{List: []*ast.Field{{Type: setType}}}}},
		}
		decls = append(decls, &ast.GenDecl{Tok: token.TYPE, Specs: []ast.Spec{&ast.TypeSpec{
			Name: ast.NewIdent(name),
			Type: &ast.StructType{Fields: &ast.FieldList{List: fields}},
		}}})
	}
	return decls
}
