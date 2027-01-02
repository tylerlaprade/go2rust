package plain

import (
	"cmp"
	"fmt"
	"go/ast"
	"go/constant"
	"go/token"
	"go/types"
	"math"
	"math/big"
	"path/filepath"
	"regexp"
	"slices"
	"strconv"
	"strings"
	"unicode/utf8"

	"golang.org/x/tools/go/packages"
)

func (j *judge) imports(path string) bool {
	if path == "flag" && j.flag != nil {
		return true
	}
	if j.local[path] != "" {
		return true
	}
	if path == "sync" && len(j.locks.beside) > 0 {
		return true
	}
	for key := range j.functions {
		if strings.HasPrefix(key, path+".") {
			return true
		}
	}
	return false
}

func (j *judge) supports(obj types.Object) bool {
	if j.local[obj.Pkg().Path()] != "" {
		return true
	}
	if obj.Parent() != obj.Pkg().Scope() {
		return false
	}
	if isSentinel(obj) && obj.Pkg().Path() == "strconv" && (obj.Name() == "ErrSyntax" || obj.Name() == "ErrRange") {
		return true
	}
	switch obj := obj.(type) {
	case *types.Const:
		return j.imports(obj.Pkg().Path())
	case *types.TypeName:
		return duration(obj.Type())
	}
	return j.functions[libraryName(obj)] != nil
}

type Refusal struct {
	Position   token.Position
	Reason     string
	NoRulesFor []string
}

func (r Refusal) String() string {
	return fmt.Sprintf("%s:%d: %s", filepath.Base(r.Position.Filename), r.Position.Line, r.Reason)
}

func Check(p *packages.Package) []string {
	j := inspect(p)
	var reasons []string
	for _, r := range j.whys {
		reasons = append(reasons, r.String())
	}
	return reasons
}

func inspect(p *packages.Package) *judge {
	j := openProgram(p, nil, map[types.Object]int{}, nil)
	planTogether([]*judge{j}, false)
	j.inspect()
	return j
}

func openProgram(p *packages.Package, local map[string]string, underscores map[types.Object]int, before *judge) *judge {
	j := &judge{Package: p, local: local, underscores: underscores, receivers: map[types.Object]bool{}, functions: libraryFunctions(), parents: map[ast.Node]ast.Node{}}
	if len(p.Syntax) == 0 {
		j.whys = append(j.whys, Refusal{Reason: "the package has no Go source files"})
		return j
	}
	if len(p.OtherFiles)+len(p.EmbedFiles)+len(p.EmbedPatterns) > 0 {
		j.no(p.Syntax[0], "a file that isn't Go is built in")
	}
	if before == nil {
		j.replaceNodes(func(n ast.Node) ast.Node {
			if paren, ok := n.(*ast.ParenExpr); ok {
				return paren.X
			}
			return nil
		})
		for _, init := range p.TypesInfo.InitOrder {
			init.Rhs = ast.Unparen(init.Rhs)
		}
	} else {
		j.receivers, j.restores, j.leftOut = before.receivers, before.restores, before.leftOut
	}
	j.gatherArguments()
	return j
}

func planTogether(judges []*judge, named bool) {
	if !named {
		planPrograms(judges)
		for _, j := range judges {
			j.separateNames()
		}
	}
	for _, j := range judges {
		j.separateErrors()
		j.textBuilders()
	}
	planPrograms(judges)
	for _, j := range judges {
		if len(j.Syntax) > 0 {
			j.plan()
		}
	}
	planBoxes(judges)
	for _, j := range judges {
		if len(j.Syntax) > 0 {
			j.planGoroutines()
			j.planFiles()
			j.planFlag()
		}
	}
	planInputText(judges)
}

func planPrograms(judges []*judge) {
	pkgs := make([]*packages.Package, len(judges))
	for i, j := range judges {
		pkgs[i] = j.Package
	}
	plan := planProgram(pkgs)
	for _, j := range judges {
		j.programPlan = plan
	}
}

func (j *judge) plan() {
	j.planRecords()
	j.planPresence()
	j.checkSharing()
	j.planLoans()
	j.checkOwnedMaps()
	j.planSlices()
	if j.Name == "main" && j.Types.Scope().Lookup("main") == nil {
		j.no(j.Syntax[0], "the program has no main function")
	}
	if j.Name != "main" && j.local == nil {
		j.no(j.Syntax[0], "it isn't a program")
	}
	for _, file := range j.Syntax {
		for _, imp := range file.Imports {
			if path, _ := strconv.Unquote(imp.Path.Value); path == "strings" || path == "strconv" {
				j.traceText()
				break
			}
		}
		if j.text != nil {
			break
		}
	}
	for _, f := range j.Syntax {
		j.indexParents(f)
	}
}

func (j *judge) inspect() {
	if len(j.Syntax) == 0 {
		return
	}
	j.planTables()
	for _, f := range j.Syntax {
		j.file(f)
	}
	j.whys = inOrder(j.whys)
}

func inOrder(whys []Refusal) []Refusal {
	slices.SortFunc(whys, func(a, b Refusal) int {
		return cmp.Or(strings.Compare(a.Position.Filename, b.Position.Filename), cmp.Compare(a.Position.Offset, b.Position.Offset), strings.Compare(a.Reason, b.Reason))
	})
	return slices.CompactFunc(whys, func(a, b Refusal) bool {
		return a.Position == b.Position && a.Reason == b.Reason && slices.Equal(a.NoRulesFor, b.NoRulesFor)
	})
}

type judge struct {
	flag *durationFlag
	*programPlan
	tables map[ast.Node]bool
	recordPlan
	slicePlan
	readerPlan
	filePlan
	linePlan
	presence
	streams    map[*ast.CallExpr]map[string]bool
	generators map[types.Object]bool
	writerPlan
	pathPlan
	goroutinePlan
	boxes *boxPlan
	*packages.Package
	loans       map[types.Object]bool
	local       map[string]string
	underscores map[types.Object]int
	receivers   map[types.Object]bool
	parents     map[ast.Node]ast.Node
	whys        []Refusal
	functions   map[string]libraryRule
	text        map[types.Object]*textSources
	sources     []*textSources
	restores    []func()
	leftOut     []Refusal
}

func (j *judge) no(at interface{ Pos() token.Pos }, why string, missing ...string) {
	j.whys = append(j.whys, Refusal{Position: j.Fset.PositionFor(at.Pos(), false), Reason: why, NoRulesFor: missing})
}

func (j *judge) missingPackage(path string) bool {
	return !j.imports(path) && (path != "sync" || len(j.goroutines) == 0)
}

func (j *judge) unsupportedType(at ast.Expr, t types.Type, reason string) {
	var missing []string
	spelling := types.TypeString(t, func(pkg *types.Package) string {
		path := pkg.Path()
		if pkg != j.Types && j.missingPackage(path) && !slices.Contains(missing, path) {
			missing = append(missing, path)
		}
		return path
	})
	if reason != "" {
		j.no(at, reason)
		if len(missing) == 0 {
			return
		}
	}
	j.no(at, "no rule covers the type "+spelling, missing...)
}

func (j *judge) indexParents(f *ast.File) {
	var way []ast.Node
	ast.Inspect(f, func(n ast.Node) bool {
		if n == nil {
			way = way[:len(way)-1]
			return true
		}
		if len(way) > 0 {
			j.parents[n] = way[len(way)-1]
		}
		way = append(way, n)
		return true
	})
}

func (j *judge) file(f *ast.File) {
	for _, group := range f.Comments {
		for _, c := range group.List {
			if strings.HasPrefix(c.Text, "//go:") && !strings.HasPrefix(c.Text, "//go:build") {
				j.no(c, "it tells Go's compiler something: "+c.Text)
			}
		}
	}
	ast.Inspect(f, func(n ast.Node) bool {
		if j.vanishes[n] {
			return false
		}
		if imp, ok := n.(*ast.ImportSpec); ok {
			if path, err := strconv.Unquote(imp.Path.Value); err == nil && j.missingPackage(path) {
				j.no(imp, "it imports "+path, path)
			}
			if imp.Name != nil && imp.Name.Name == "." {
				j.no(imp, "it imports a package's names without the package's name")
			}
			return false
		}
		if n == nil || n == f.Name || j.locks.covered[n] {
			return false
		}
		if id, ok := n.(*ast.Ident); ok && j.TypesInfo.Defs[id] != nil && !j.nameStands(id) {
			j.no(id, "Rust would read the name "+id.Name+" as something else")
		}
		if e, ok := n.(ast.Expr); ok {
			j.expression(e)
		} else {
			j.statement(n)
		}
		return true
	})
}
func (j *judge) nameStands(id *ast.Ident) bool {
	obj := j.TypesInfo.Defs[id]
	if strings.ContainsFunc(id.Name, func(r rune) bool { return r >= utf8.RuneSelf }) {
		return false
	}
	f, ok := obj.(*types.Func)
	return !ok || f.Signature().Recv() != nil || !slices.Contains(closureNames, unmarked(j.rustName(f)))
}

func (j *judge) simple(t types.Type) bool {
	if duration(t) {
		return true
	}
	t = types.Unalias(t)
	if n, ok := t.(*types.Named); ok && (n.Obj().Pkg() != j.Types && (n.Obj().Pkg() == nil || j.local[n.Obj().Pkg().Path()] == "")) {
		return false
	}
	if isTypeParameter(t) {
		return true
	}
	switch t := t.Underlying().(type) {
	case *types.Basic:
		return t.Info()&(types.IsInteger|types.IsFloat|types.IsString|types.IsBoolean) != 0 && t.Kind() != types.Uintptr
	case *types.Array:
		return j.simple(t.Elem()) && !open(t)
	case *types.Struct:
		for f := range t.Fields() {
			if f.Name() == "_" || !j.simple(f.Type()) && !j.sharedPointer(f.Type()) || long(f.Type()) {
				return false
			}
		}
		return true
	}
	return false
}
func (j *judge) many(t types.Type) bool {
	switch t := t.Underlying().(type) {
	case *types.Slice:
		if inner := borrowedList(t.Elem()); inner != nil {
			return j.simple(inner.Elem()) && !long(inner.Elem())
		}
		return (network(t.Elem()) || j.simple(t.Elem()) || j.sharedPointer(t.Elem())) && !long(t.Elem())
	case *types.Map:
		key, unnamed := t.Key().(*types.Basic)
		_, one := t.Elem().Underlying().(*types.Basic)
		return unnamed && (one && j.simple(t.Elem()) || j.ownsRecords(t)) && key.Info()&(types.IsString|types.IsInteger|types.IsBoolean) != 0 && key.Kind() != types.Uintptr
	}
	return false
}

func long(t types.Type) bool {
	a, ok := t.Underlying().(*types.Array)
	return ok && (a.Len() > 32 || long(a.Elem()))
}

func longOfMore(t types.Type) bool {
	a, ok := t.Underlying().(*types.Array)
	if !ok {
		return false
	}
	inner := a.Elem()
	for {
		next, ok := inner.Underlying().(*types.Array)
		if !ok {
			break
		}
		inner = next.Elem()
	}
	number, unnamed := types.Unalias(inner).(*types.Basic)
	return longOfMore(a.Elem()) || a.Len() > 32 && !(unnamed && is(number, types.IsNumeric|types.IsBoolean))
}

func is(t types.Type, info types.BasicInfo) bool {
	b, ok := t.Underlying().(*types.Basic)
	return ok && b.Info()&info != 0
}

func (j *judge) statement(n ast.Node) {
	switch n := n.(type) {
	case *ast.File, *ast.CommentGroup, *ast.Comment, *ast.GenDecl, *ast.FieldList, *ast.Field,
		*ast.BlockStmt, *ast.ExprStmt, *ast.IfStmt, *ast.ForStmt, *ast.CaseClause, *ast.ReturnStmt,
		*ast.DeclStmt, *ast.LabeledStmt, *ast.EmptyStmt:
	case *ast.SwitchStmt:
		for _, test := range caseTests(n) {
			j.comparison(test)
		}
	case *ast.DeferStmt:
		j.defers(n)
	case *ast.GoStmt:
		if _, planned := j.goroutines[n]; !planned {
			j.no(n, "it starts a goroutine in a form no rule covers")
		}
	case *ast.TypeSpec:
		j.typeParameters(n.TypeParams)
		j.genericRecord(n)
		if _, ok := n.Type.(*ast.StructType); !ok && !n.Assign.IsValid() {
			if _, ok := j.TypesInfo.Defs[n.Name].Type().Underlying().(*types.Struct); ok {
				j.no(n, "a new record type is defined from another record")
			}
		}
		if _, value := lockedValue(j.TypesInfo.Defs[n.Name].Type()); j.locks.broken[value] {
			j.no(n, "a lock doesn't cover every use of the value beside it")
		}
		if value := j.locks.lockOf(j.TypesInfo.Defs[n.Name].Type()); value != nil && !j.locksAway(value) {
			j.no(n, "no rule keeps this kind of value under a lock")
		}
		if long(j.TypesInfo.Defs[n.Name].Type()) {
			j.no(n, "a named type is a long array")
		}
	case *ast.FuncDecl:
		j.rowsSignature(n)
		if recv := j.TypesInfo.Defs[n.Name].(*types.Func).Signature().Recv(); recv != nil {
			if j.textOf(recv.Type()) != nil {
				j.textMethod(n)
			} else if _, ok := recv.Type().Underlying().(*types.Struct); !ok && !namedRows(recv.Type()) && !j.lentPointer(recv.Type()) && !j.sharedPointer(recv.Type()) {
				j.no(n, "a method needs a receiver other than a record")
			}
		}
		if n.Body == nil || n.Name.Name == "init" {
			j.no(n, "a function has no body or is init")
		}
		j.typeParameters(n.Type.TypeParams)
	case *ast.ValueSpec:
		for _, name := range n.Names {
			if v, ok := j.TypesInfo.Defs[name].(*types.Var); ok && j.pointer(v.Type()) && !j.sharedPointer(v.Type()) && len(n.Values) == 0 {
				j.no(name, "a pointer starts out nil")
			}
			if _, ok := j.TypesInfo.Defs[name].(*types.Var); ok && j.outsideFunctions(n) && !j.sentinel(n) && !j.static(n, name) {
				j.no(name, "a package variable starts in a way no rule covers")
			}
			if c, ok := j.TypesInfo.Defs[name].(*types.Const); ok && c.Parent() == j.Types.Scope() && is(c.Type(), types.IsString) {
				if _, unnamed := c.Type().(*types.Basic); !unnamed && j.textOf(c.Type()) == nil {
					j.no(name, "a constant is text of a named type")
				}
			}
		}
	case *ast.AssignStmt:
		j.movesParameter(n)
		for _, to := range n.Lhs {
			if len(n.Lhs) > 1 && n.Tok == token.ASSIGN && j.addressedPlace(to) {
				j.no(to, "a parallel assignment can write through a saved address")
			}
			j.changed(to)
		}
		if n.Tok == token.ADD_ASSIGN && is(j.TypesInfo.TypeOf(n.Lhs[0]), types.IsString) {
			j.readsWhatItChanges(n, []ast.Expr{n.Lhs[0], n.Rhs[0]})
		}
		if n.Tok == token.SHL_ASSIGN || n.Tok == token.SHR_ASSIGN {
			j.shift(n, n.Lhs[0], n.Rhs[0])
		}
	case *ast.IncDecStmt:
		j.changed(n.X)
	case *ast.RangeStmt:
		if n.Tok == token.ASSIGN {
			j.no(n, "a loop sets a variable from outside")
		}
		through := ast.Unparen(n.X)
		if j.lentWhole(through) {
			through = ast.Unparen(pointee(through))
		}
		if id, ok := through.(*ast.Ident); ok && !is(j.TypesInfo.TypeOf(id), types.IsInteger) && (j.assigns(n.Body, j.TypesInfo.ObjectOf(id)) || j.many(j.TypesInfo.TypeOf(n.X)) && j.changesWhatItReads(n, j.TypesInfo.ObjectOf(id))) {
			j.no(n, "a loop changes what it goes through")
		}
		if j.loopChangesHeldList(n) {
			j.no(n, "a loop changes what it goes through")
		}
		switch ast.Unparen(n.X).(type) {
		case *ast.SelectorExpr, *ast.IndexExpr:
			if is(j.TypesInfo.TypeOf(n.X), types.IsString) && j.TypesInfo.Types[n.X].Value == nil {
				j.no(n, "a loop goes through text kept inside something else")
			}
		}
	case *ast.BranchStmt:
		if n.Tok == token.GOTO {
			j.no(n, "it has a goto")
		}
	default:
		j.no(n, fmt.Sprintf("no rule covers %T", n))
	}
}
func (j *judge) shift(at ast.Node, x, count ast.Expr) {
	n := j.TypesInfo.Types[count].Value
	if _, number := types.Unalias(j.TypesInfo.TypeOf(x)).Underlying().(*types.Basic); n != nil && number {
		if places, exact := constant.Uint64Val(constant.ToInt(n)); exact && places < 8*uint64(j.TypesSizes.Sizeof(j.TypesInfo.TypeOf(x))) {
			return
		}
	}
	j.no(at, "it shifts by a number that isn't fixed, or by every bit")
}

func (j *judge) comparison(x *ast.BinaryExpr) {
	j.compareErrors(x)
	j.comparesShared(x)
}

func (j *judge) writes(n ast.Node) []ast.Expr {
	switch n := n.(type) {
	case *ast.AssignStmt:
		return n.Lhs
	case *ast.IncDecStmt:
		return []ast.Expr{n.X}
	case *ast.UnaryExpr:
		if j.scanAddress(n) {
			return []ast.Expr{n.X}
		}
	case *ast.SliceExpr:
		if j.fillsFromInput(n) {
			return []ast.Expr{n.X}
		}
	case *ast.CallExpr:
		return j.changedPlaces(n)
	}
	return nil
}

func (j *judge) changes(n ast.Node) []ast.Expr {
	if c, ok := n.(*ast.CallExpr); ok && (j.builtin(c) == "delete" || j.sorts(c)) {
		return c.Args[:1]
	}
	return j.writes(n)
}

func (j *judge) changesCells(body ast.Node) bool {
	for n := range ast.Preorder(body) {
		if c, ok := n.(*ast.CallExpr); ok && j.callsTheProgram(c) {
			return true
		}
		if slices.ContainsFunc(j.changes(n), func(place ast.Expr) bool {
			_, whole := ast.Unparen(place).(*ast.StarExpr)
			return whole || j.throughCell(place)
		}) {
			return true
		}
	}
	return false
}

func (j *judge) copiesItem(loop *ast.RangeStmt, item types.Object) bool {
	return j.changesWhatItReads(loop, item) || j.hasCells(item.Type()) && j.changesCells(loop.Body)
}

func (j *judge) assigns(body ast.Node, v types.Object) bool {
	for n := range ast.Preorder(body) {
		for _, place := range j.writes(n) {
			if id, ok := ast.Unparen(place).(*ast.Ident); ok && j.TypesInfo.Uses[id] == v {
				return true
			}
		}
	}
	return false
}

func (j *judge) changesPart(body ast.Node, v types.Object) bool {
	for n := range ast.Preorder(body) {
		for _, place := range j.writes(n) {
			if root, _ := j.rootOf(place); root != nil && root == v {
				return true
			}
		}
	}
	return false
}

func (j *judge) changed(e ast.Expr) {
	whole := e
	for {
		switch x := e.(type) {
		case *ast.Ident:
			if j.loans[j.TypesInfo.Uses[x]] {
				j.no(x, "a borrowed list is reassigned")
			}
			if isSentinel(j.TypesInfo.ObjectOf(x)) {
				j.no(x, "a shared error is reassigned")
			}
			if j.owners[j.TypesInfo.Uses[x]] && isTypeParameter(j.TypesInfo.TypeOf(x)) {
				j.no(x, "a value of any type is replaced while a pointer leads to it")
			}
			return
		case *ast.StarExpr:
			if j.lentPointer(j.TypesInfo.TypeOf(x.X)) {
				e = x.X
				continue
			}
			if pointedParameter(j.TypesInfo.TypeOf(x.X)) != nil {
				j.no(x, "a value is replaced through a pointer to a type parameter")
				return
			}
			if j.pointer(j.TypesInfo.TypeOf(x.X)) {
				return
			}
			j.no(x, "no rule covers *ast.StarExpr")
			return
		case *ast.ParenExpr:
			e = x.X
		case *ast.UnaryExpr:
			if x.Op != token.AND {
				j.no(x, "something is changed that isn't a variable")
				return
			}
			e = x.X
		case *ast.SelectorExpr:
			if x != ast.Unparen(whole) && j.cellField(x) != nil {
				j.no(x, "a part of a shared record's field is changed")
			}
			if j.sharedPointer(j.TypesInfo.TypeOf(x.X)) {
				return
			}
			e = x.X
		case *ast.IndexExpr:
			if j.many(j.TypesInfo.TypeOf(x.X)) {
				j.element(whole, x)
				return
			}
			e = x.X
		default:
			j.no(e, "something is changed that isn't a variable")
			return
		}
	}
}

func (j *judge) expression(e ast.Expr) {
	if s, ok := e.(*ast.SelectorExpr); j.handles[e] || j.boxes.unread[e] || ok && j.namesStderr(s.Sel) {
		return
	}
	if id, ok := e.(*ast.Ident); ok {
		if j.namesStderr(id) {
			return
		}
		if j.networkValue(id) || j.fileUse(id) || j.data[j.TypesInfo.Defs[id]] || j.readerUse(id) {
			return
		}
		if v := j.TypesInfo.Defs[id]; j.owners[v] {
			switch parent := j.parents[id].(type) {
			case *ast.AssignStmt:
				if len(parent.Lhs) != len(parent.Rhs) {
					j.no(id, "the address of a record returned in a tuple is kept")
				}
			case *ast.ValueSpec:
				if len(parent.Values) != 0 && len(parent.Values) != len(parent.Names) {
					j.no(id, "the address of a record returned in a tuple is kept")
				}
			default:
				j.no(id, "the address of a parameter, result or loop variable is kept")
			}
		}
		if s, ok := j.parents[id].(*ast.SelectorExpr); ok && j.isArgList(s) && s.Sel == id {
			if c, ok := j.parents[s].(*ast.CallExpr); j.paths[s] || ok && j.builtin(c) == "len" {
				return
			}
		}
		j.name(id)
		j.keepsStatic(id)
	}
	tv := j.TypesInfo.Types[e]
	if tv.Type != nil && !tv.IsNil() && !failure(tv.Type) && !tv.IsType() && j.errorDestination(e) {
		if _, tuple := tv.Type.(*types.Tuple); !tuple && !j.singleError(tv.Type) {
			j.no(e, "a user-defined value is stored as an error")
		}
	}
	if tv.Type != nil && !tv.IsType() && j.textOf(tv.Type) != nil {
		j.textUse(e)
	}
	if id, ok := e.(*ast.Ident); ok && j.TypesInfo.ObjectOf(id) != nil {
		o := j.TypesInfo.ObjectOf(id)
		switch o.(type) {
		case *types.PkgName, *types.Label:
			return
		case *types.TypeName:
			if tv.Type == nil && j.TypesInfo.Uses[id] != nil {
				return
			}
		}
		tv.Type = o.Type()
	}
	if tv.Value != nil {
		if tv.Value.Kind() == constant.String && !utf8.ValidString(constant.StringVal(tv.Value)) {
			j.no(e, "a constant holds broken text")
		}
		if !is(tv.Type, types.IsInteger|types.IsFloat|types.IsString|types.IsBoolean) {
			j.unsupportedType(e, tv.Type, "")
		}
		if c, ok := e.(*ast.CallExpr); ok && is(tv.Type, types.IsString) && !is(j.TypesInfo.TypeOf(c.Args[0]), types.IsString) {
			j.no(e, "a number is turned into its letter")
		}
		return
	}
	if tv.IsType() && network(tv.Type) {
		if star, ok := e.(*ast.StarExpr); ok {
			if sel, ok := star.X.(*ast.SelectorExpr); ok {
				j.handles[sel], j.handles[sel.Sel] = true, true
				return
			}
		}
	}
	if tv.Type != nil && networkList(tv.Type) {
		switch e.(type) {
		case *ast.CompositeLit, *ast.IndexExpr, *ast.SelectorExpr:
			j.no(e, "a network list must contain only checked networks")
		}
	}
	if sel, ok := e.(*ast.SelectorExpr); ok && j.methodOfShared(sel) {
		j.no(e, "a shared record's method is named without a record")
	} else if ok && j.methodOfNil(sel) {
		j.no(e, "a method is called on a pointer that may be nil")
	}
	switch e := e.(type) {
	case *ast.Ident, *ast.BasicLit, *ast.ParenExpr, *ast.SelectorExpr, *ast.CompositeLit, *ast.KeyValueExpr,
		*ast.IndexListExpr, *ast.ArrayType, *ast.MapType, *ast.StructType, *ast.FuncType:
	case *ast.Ellipsis:
		if _, ok := j.parents[e].(*ast.ArrayType); !ok {
			j.no(e, "it takes any number of arguments")
		}
	case *ast.SliceExpr:
		if j.fillsFromInput(e) {
			return
		}
		if (!j.byteValue(e.X) && !j.view(e.X) && !j.tail(e) && !j.leavesOutLast(e)) || e.Slice3 {
			j.no(e, "no rule covers this slice view")
		}
	case *ast.IndexExpr:
		if j.changesPlace(e.Index, e.X) {
			j.no(e, "a list is read at a place found by changing it")
		}
		if index := j.TypesInfo.Types[e.Index]; index.Value == nil {
			if is(index.Type, types.IsInteger) && !j.isMap(e.X) && j.size(index.Type) > j.size(types.Typ[types.Uintptr]) {
				j.no(e, "the index is wider than a pointer")
			}
		}
	case *ast.UnaryExpr:
		if j.scanAddress(e) {
			return
		}
		if e.Op == token.AND && (j.address(e.X) || j.lentPointer(tv.Type) || j.addressShared(e)) {
			break
		}
		if !slices.Contains([]token.Token{token.ADD, token.SUB, token.NOT, token.XOR}, e.Op) {
			j.no(e, "it uses "+e.Op.String())
		}
	case *ast.StarExpr:
		if !j.pointer(tv.Type) && !j.pointer(j.TypesInfo.TypeOf(e.X)) {
			j.no(e, "no rule covers *ast.StarExpr")
		}
	case *ast.BinaryExpr:
		j.comparison(e)
		if is(j.TypesInfo.TypeOf(e.X), types.IsString) {
			j.readsWhatItChanges(e, []ast.Expr{e.X, e.Y})
		}
		if e.Op == token.SHL || e.Op == token.SHR {
			j.shift(e, e.X, e.Y)
		}
	case *ast.CallExpr:
		j.call(e)
		return
	case *ast.FuncLit:
		if !j.calledAtOnce(e) && !j.startedHere(e) {
			j.no(e, "a function written in place is kept")
		}
		return
	default:
		j.no(e, fmt.Sprintf("no rule covers %T", e))
	}
	if list, ok := e.(*ast.CompositeLit); ok && j.leftNil(list) {
		j.no(e, "a record is made without its map, which stays nil")
	}
	t := tv.Type
	if index, ok := e.(*ast.IndexExpr); ok && j.isMap(index.X) {
		t = j.TypesInfo.TypeOf(index.X).Underlying().(*types.Map).Elem()
	}
	if list, ok := e.(*ast.CompositeLit); ok && j.many(t) && j.length(list) > 1000 {
		j.no(e, "a list is written out at great length")
	}
	switch {
	case t != nil && longOfMore(t):
		j.no(e, "a long array holds more than plain numbers")
	case t != nil && (j.simple(t) || j.holdsList(t)) && j.size(types.Default(t)) > 1024 && !j.tables[e]:
		j.no(e, "a value is too big for a program's first stack")
	case t == nil || j.pointer(t) || failure(t) || tv.IsNil() || j.simple(t) || j.isFunction(e):
	case j.holdsList(t):
		if !tv.IsType() && !j.staysPut(e) {
			reason := "a record that holds a list is copied or passed"
			if j.holdsLock(t) {
				reason = "a record that holds a lock is copied, compared or passed"
				if address, ok := j.parents[j.reader.outer(e)].(*ast.UnaryExpr); ok && address.Op == token.AND {
					reason = "a pointer to a record that holds a lock is kept or returned"
				}
			}
			j.no(e, reason)
		}
	case namedRows(t):
		if !tv.IsType() && !j.rowsUse(e) {
			j.no(e, "a named list of rows may be shared or used outside its owner")
		}
	case !j.many(t):
		j.unsupportedType(e, t, "")
	case j.view(e):
		if !j.viewUse(e) {
			j.no(e, "a shared slice is used outside its local bindings")
		}
	case !tv.IsType() && !j.oneOwner(e):
		j.unsupportedType(e, t, "a list or map is passed, copied or kept")
	}
}

func (j *judge) length(list *ast.CompositeLit) int64 {
	next, most := int64(0), int64(0)
	for _, x := range list.Elts {
		if pair, ok := x.(*ast.KeyValueExpr); ok && !j.isMap(list) {
			next, _ = constant.Int64Val(j.TypesInfo.Types[pair.Key].Value)
		}
		next++
		most = max(most, next)
	}
	return most
}

func (j *judge) isMap(e ast.Expr) bool {
	_, ok := j.TypesInfo.TypeOf(e).Underlying().(*types.Map)
	return ok
}

func (j *judge) oneOwner(e ast.Expr) bool {
	if view, ok := e.(*ast.SliceExpr); ok {
		if j.tail(view) || j.leavesOutLast(view) {
			return true
		}
		switch j.parents[e].(type) {
		case *ast.AssignStmt, *ast.ValueSpec:
			return j.viewUse(e)
		}
		return false
	}
	e = j.reader.outer(e)
	if j.namesField(e) || (j.heldList(e) || j.lentWhole(e)) && j.heldListUse(e) {
		return true
	}
	_, literal := e.(*ast.CompositeLit)
	switch p := j.parents[e].(type) {
	case *ast.CompositeLit:
		return (borrowedList(j.TypesInfo.TypeOf(e)) != nil || j.fillsField(e)) && (literal || j.returnsList(e) && j.fillsField(e))
	case *ast.KeyValueExpr:
		return j.freshList(e) && j.fillsField(e)
	case *ast.SliceExpr:
		return p.X == e && (j.tail(p) || j.leavesOutLast(p))
	case *ast.UnaryExpr:
		return j.lentCollection(j.TypesInfo.TypeOf(p))
	case *ast.ReturnStmt:
		if len(p.Results) > 1 {
			return j.separateLists(p)
		}
		return len(p.Results) == 1 && borrowedCollection(j.TypesInfo.TypeOf(e)) && (literal || j.returnsList(e) || j.object(e) != nil && !j.loans[j.object(e)] && !packageVariable(j.object(e)))
	case *ast.Field:
		if len(p.Names) == 0 && borrowedCollection(j.TypesInfo.TypeOf(e)) {
			fields, ok := j.parents[p].(*ast.FieldList)
			if !ok {
				return false
			}
			fn, ok := j.parents[fields].(*ast.FuncType)
			if !ok || fields != fn.Results {
				return false
			}
			if len(fields.List) == 1 {
				return true
			}
			decl, ok := j.parents[fn].(*ast.FuncDecl)
			return ok && listResults(j.TypesInfo.Defs[decl.Name].(*types.Func).Signature().Results())
		}
		return j.loans[j.object(e)]
	case *ast.IndexExpr:
		return p.X == e && !literal
	case *ast.RangeStmt:
		return p.X == e || p.Value == e && j.loans[j.object(e)]
	case *ast.CallExpr:
		if j.builtin(p) == "append" && p.Args[0] != e {
			return literal || j.movesRow(p)
		}
		if j.sorts(p) && p.Args[0] == e || j.commandList(p, e) {
			return true
		}
		return j.lends(p, e) || j.joinsList(p, e) || j.builtin(p) != "" && p.Args[0] == e && !literal
	case *ast.AssignStmt:
		return (j.grows(p) || j.shrinks(p)) && p.Lhs[0] == e || j.replaces(p) && p.Rhs[0] == e || j.renews(p) || p.Tok == token.DEFINE && (literal || j.returnsList(e) || slices.Contains(p.Lhs, e) && j.madeHere(p.Lhs, p.Rhs, e))
	case *ast.SelectorExpr:
		return packageVariable(j.variable(p)) && j.oneOwner(p)
	case *ast.ValueSpec:
		return literal || packageVariable(j.object(e)) || j.returnsList(e) || p.Values == nil && !j.isMap(e) || j.madeHere(identsOf(p.Names), p.Values, e)
	}
	return false
}

func identsOf(names []*ast.Ident) []ast.Expr {
	all := make([]ast.Expr, len(names))
	for i, name := range names {
		all[i] = name
	}
	return all
}

func (j *judge) madeHere(names, values []ast.Expr, name ast.Expr) bool {
	at := slices.Index(names, name)
	if at >= 0 && len(values) == 1 && len(names) > 1 {
		c, ok := values[0].(*ast.CallExpr)
		if !ok || j.TypesInfo.Defs[name.(*ast.Ident)] == nil || j.view(name) {
			return false
		}
		fn := j.callee(c)
		return j.ownFunction(fn) && listResults(fn.Signature().Results())
	}
	if at < 0 || len(names) != len(values) {
		return false
	}
	_, literal := values[at].(*ast.CompositeLit)
	return (literal || j.builtin(values[at]) == "make" || j.returnsList(values[at])) && j.TypesInfo.Defs[name.(*ast.Ident)] != nil
}

func (j *judge) isFunction(e ast.Expr) bool {
	switch p := j.parents[e].(type) {
	case *ast.CallExpr:
		return p.Fun == e
	case *ast.SelectorExpr:
		return p.Sel == e && j.isFunction(p)
	case *ast.IndexExpr:
		return p.X == e && j.isFunction(p)
	case *ast.IndexListExpr:
		return p.X == e && j.isFunction(p)
	case *ast.FuncLit:
		return p.Type == e
	case *ast.FuncDecl:
		return true
	}
	_, name := e.(*ast.Ident)
	return name && j.TypesInfo.Types[e].Type == nil && j.TypesInfo.ObjectOf(e.(*ast.Ident)) == nil
}
func (j *judge) name(id *ast.Ident) {
	o := j.TypesInfo.ObjectOf(id)
	if o == nil {
		return
	}
	switch o := o.(type) {
	case *types.Builtin:
		if !slices.Contains([]string{"len", "cap", "append", "delete", "make", "panic", "print", "println"}, o.Name()) {
			j.no(id, "it uses "+o.Name())
		}
		return
	case *types.Nil:
		if (len(j.records) != 0 || j.elementPointers) && !j.errorDestination(id) {
			j.no(id, "a shared pointer may be nil")
		}
		return
	}
	if o.Pkg() != nil && o.Pkg() != j.Types && !j.supports(o) {
		path := o.Pkg().Path()
		why := "it uses " + libraryName(o)
		if j.missingPackage(path) {
			j.no(id, why, path)
		} else {
			j.no(id, why)
		}
	}
}

func (j *judge) call(c *ast.CallExpr) {
	if len(c.Args) == 1 {
		if _, tuple := j.TypesInfo.TypeOf(c.Args[0]).(*types.Tuple); tuple {
			j.no(c, "one call supplies several arguments to another")
			return
		}
	}
	if j.errorCall(c) {
		return
	}
	if f := j.callee(c); f != nil && f.Pkg() == nil && j.boxes.words[c] == nil {
		j.noError(c, "an error's text is kept or changed")
	}
	j.changesText(c)
	fun := j.TypesInfo.Types[c.Fun]
	if fun.IsType() {
		if j.rawConversion(c) {
			parent, ok := j.parents[c].(*ast.CallExpr)
			if !ok || !(j.functionName(parent) == "strings.SplitAfter" && parent.Args[0] == c || plainText(fun.Type) && j.byteText[j.parameter(parent, c)]) {
				j.no(c, "file bytes may not be valid UTF-8 here")
			}
			return
		}
		from := j.TypesInfo.TypeOf(c.Args[0])
		if j.byteLetter(c) {
			return
		}
		if is(fun.Type, types.IsString) != is(from, types.IsString) || is(fun.Type, types.IsInteger) && is(from, types.IsFloat) || !is(fun.Type, types.IsString|types.IsInteger|types.IsFloat|types.IsBoolean) {
			j.no(c, "no rule covers this conversion")
		}
		return
	}
	if name := j.builtin(c); name != "" {
		if name == "print" || name == "println" {
			j.printsPlainly(c)
			return
		}
		if name == "panic" {
			j.panics(c)
			return
		}
		j.manages(c, name)
		return
	}
	if j.sorts(c) {
		if _, ok := j.sliceOrder(c); !ok {
			j.no(c, "a sort needs a comparison of the same key on two elements of its own list")
		} else {
			j.vanishes[c.Args[1]] = true
		}
		return
	}
	j.checkNetworkArguments(c)
	j.checkLending(c)
	if j.returnsList(c) && !j.oneOwner(c) {
		j.no(c, "a returned list is shared")
	}
	if name, ok := strings.CutPrefix(j.functionName(c), "log."); ok && j.callee(c).Signature().Recv() == nil {
		j.logCall(c, name)
		return
	}
	if s, ok := ast.Unparen(c.Fun).(*ast.SelectorExpr); ok {
		if f, ok := j.TypesInfo.Uses[s.Sel].(*types.Func); ok && f.Pkg() != nil && f.Pkg().Path() == "fmt" && f.Signature().Recv() == nil {
			if f.Name() == "Scan" || f.Name() == "Scanln" {
				j.checkScan(c)
				return
			}
			j.prints(c, f.Name())
			return
		}
	}
	switch j.functionName(c) {
	case "net.ParseCIDR", "os.Open", "os.Create", "os.Remove", "bufio.NewReader", "bufio.NewScanner", "bufio.NewWriter", "os.ReadFile":
		return
	}
	if t := j.TypesInfo.TypeOf(c); t != nil {
		if all, ok := t.(*types.Tuple); ok {
			j.tupleStore(c, all)
			for v := range all.Variables() {
				if !failure(v.Type()) && !j.simple(v.Type()) && !j.many(v.Type()) && !j.sharedPointer(v.Type()) {
					j.unsupportedType(c, v.Type(), "")
				}
			}
		} else if !failure(t) && !j.simple(t) && !j.many(t) && !j.pointer(t) {
			j.unsupportedType(c, t, "")
		}
	}
}

var verb = regexp.MustCompile(`^%(?:%|(-?|\+?0?)([1-9][0-9]{0,2})?([vdstwq]))`)

func (j *judge) prints(c *ast.CallExpr, name string) {
	args := c.Args
	j.readsWhatItChanges(c, args)
	_, alone := j.parents[c].(*ast.ExprStmt)
	if _, later := j.parents[c].(*ast.DeferStmt); !alone && !later && (name == "Print" || name == "Println" || name == "Printf" || printsTo("fmt."+name)) {
		j.no(c, "it asks how much was printed")
	}
	if printsTo("fmt." + name) {
		if !j.isStderr(args[0]) {
			j.no(args[0], "it prints to something other than standard output or standard error")
			return
		}
		args, name = args[1:], "P"+strings.TrimPrefix(name, "Fp")
	}
	if c.Ellipsis.IsValid() {
		j.no(c, "it prints a list of things")
		return
	}
	if j.printsRows(c) {
		return
	}
	if name == "Print" || name == "Println" {
		for _, a := range args {
			if !failure(j.TypesInfo.TypeOf(a)) && !j.printable(a, "v") {
				j.no(a, "it prints a "+j.TypesInfo.TypeOf(a).String())
			}
		}
		return
	}
	if name != "Printf" && name != "Sprintf" {
		return
	}
	format := j.TypesInfo.Types[args[0]].Value
	if format == nil {
		j.no(c, "what a pattern prints isn't written out")
		return
	}
	rest, args := constant.StringVal(format), args[1:]
	for at := strings.Index(rest, "%"); at >= 0; at = strings.Index(rest, "%") {
		m := verb.FindStringSubmatch(rest[at:])
		if m == nil || m[3] != "" && len(args) == 0 {
			j.no(c, "no rule covers its pattern")
			return
		}
		rest = rest[at+len(m[0]):]
		if m[3] == "" {
			continue
		}
		if m[3] == "q" && m[0] != "%q" || !j.printable(args[0], m[3]) && j.wrongStringVerb(args[0], m[0]) == "" || m[3] == "w" && !j.boxes.made[c] || m[3] != "d" && strings.ContainsAny(m[1], "+0") {
			j.no(args[0], "it prints a "+j.TypesInfo.TypeOf(args[0]).String()+" with "+m[0])
		}
		if j.byteValue(args[0]) && (name == "Sprintf" || m[1]+m[2] != "") {
			j.no(args[0], "file text may contain bytes outside UTF-8 here")
		}
		args = args[1:]
	}
	if len(args) > 0 {
		j.no(c, "no rule covers its pattern")
	}
}

func (j *judge) wrongStringVerb(x ast.Expr, verb string) string {
	t, ok := types.Unalias(j.TypesInfo.TypeOf(x)).(*types.Basic)
	if verb != "%s" || !ok || t.Info()&types.IsInteger == 0 {
		return ""
	}
	return types.Typ[t.Kind()].Name()
}

func (j *judge) printable(a ast.Expr, verb string) bool {
	t := j.TypesInfo.TypeOf(a)
	if failure(t) {
		return verb == "v" || (verb == "s" || verb == "w") && j.boxes.holds(j.object(a))
	}
	if _, unnamed := types.Unalias(t).(*types.Basic); !unnamed {
		return false
	}
	switch verb {
	case "v":
		if k := j.TypesInfo.Types[a].Value; k != nil && is(t, types.IsFloat) {
			return sameText(k, t)
		}
		return is(t, types.IsString|types.IsInteger|types.IsBoolean)
	case "q":
		return types.Identical(t, types.Typ[types.Int32])
	case "d":
		return is(t, types.IsInteger)
	case "s":
		return is(t, types.IsString)
	case "t":
		return is(t, types.IsBoolean)
	}
	return false
}

func sameText(k constant.Value, t types.Type) bool {
	f, _ := constant.Float64Val(constant.ToFloat(k))
	if b, ok := t.Underlying().(*types.Basic); ok && b.Kind() == types.Float32 {
		f32, _ := constant.Float32Val(constant.ToFloat(k))
		return fmt.Sprint(f32) == strconv.FormatFloat(float64(f32), 'f', -1, 32) && !halfway(float64(f32), 32)
	}
	return fmt.Sprint(f) == strconv.FormatFloat(f, 'f', -1, 64) && !halfway(f, 64)
}

func halfway(f float64, bits int) bool {
	short, _, _ := strings.Cut(strconv.FormatFloat(math.Abs(f), 'e', -1, bits), "e")
	exact, _, _ := strings.Cut(new(big.Float).SetFloat64(math.Abs(f)).Text('e', 1100), "e")
	exact = strings.TrimRight(exact, "0")
	return len(exact) == len(strings.TrimSuffix(short, ".0"))+1 && strings.HasSuffix(exact, "5")
}
