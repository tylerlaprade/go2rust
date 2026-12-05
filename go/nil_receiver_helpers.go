package main

import (
	"go/ast"
	"go/token"
	"go/types"
	"sort"
	"strings"
)

var currentNilPointerReceiverMethodHelpers map[string]string

func setCurrentNilPointerReceiverMethodHelpers(helpers map[string]string) func() {
	previous := currentNilPointerReceiverMethodHelpers
	currentNilPointerReceiverMethodHelpers = helpers
	return func() {
		currentNilPointerReceiverMethodHelpers = previous
	}
}

func collectNilPointerReceiverMethodHelpers(file *ast.File, typeInfo *TypeInfo, methods map[string][]*ast.FuncDecl) map[string]string {
	if file == nil || typeInfo == nil || typeInfo.info == nil {
		return nil
	}
	index := newNilAwareMethodIndex(typeInfo, methods)
	helpers := otherFileNilAwareMethodHelpers(typeInfo, index)
	if len(methods) == 0 {
		return helpers
	}

	declaredMethods := make(map[string]*types.Func)
	for _, methodList := range methods {
		for _, method := range methodList {
			fn := methodFuncForDecl(method, typeInfo)
			key := methodOverrideKey(fn)
			if key != "" {
				declaredMethods[key] = fn
			}
		}
	}
	if len(declaredMethods) == 0 {
		return helpers
	}

	if helpers == nil {
		helpers = make(map[string]string)
	}
	// A method that tests its receiver for nil is written for a nil
	// receiver: recursion over a list or a tree ends on one. So is one that
	// never reads its receiver. Every call on a pointer goes through the
	// helper, which takes the pointer.
	for _, methodList := range methods {
		for _, method := range methodList {
			fn := methodFuncForDecl(method, typeInfo)
			key := methodOverrideKey(fn)
			if key == "" {
				continue
			}
			if !index.runsForNilReceiver(method) {
				// A method of the same name translated before, from another
				// program in this process, says nothing about this one.
				delete(nilAwareMethodHelpers, key)
				delete(nilAwareMethodHelperHomes, key)
				continue
			}
			helpers[key] = nilPointerReceiverMethodHelperName(fn)
			nilAwareMethodHelpers[key] = true
			if fn.Pkg() != nil {
				nilAwareMethodHelperHomes[key] = nilAwareMethodHelperHome{pkgPath: fn.Pkg().Path(), helperName: helpers[key]}
			}
		}
	}
	ast.Inspect(file, func(node ast.Node) bool {
		call, ok := node.(*ast.CallExpr)
		if !ok {
			return true
		}
		sel, ok := unwrapParens(call.Fun).(*ast.SelectorExpr)
		if !ok {
			return true
		}
		method := selectedMethodFuncFromTypeInfo(typeInfo, sel)
		key := methodOverrideKey(method)
		if _, declared := declaredMethods[key]; !declared {
			return true
		}
		if !isTypedNilPointerReceiverMethodCall(typeInfo, sel, method) {
			return true
		}
		helpers[key] = nilPointerReceiverMethodHelperName(method)
		return true
	})

	if len(helpers) == 0 {
		return nil
	}
	return helpers
}

// otherFileNilAwareMethodHelpers names, for the file being written, the
// helpers of the methods that test their receiver for nil and are declared
// in another file of the package, as time's (*Location).get is for a call in
// time.go: the helper is in that file's module.
func otherFileNilAwareMethodHelpers(typeInfo *TypeInfo, index *nilAwareMethodIndex) map[string]string {
	ctx := GetTranspileContext()
	if ctx == nil {
		return nil
	}
	helpers := otherPackageNilAwareMethodHelpers(ctx, typeInfo)
	if ctx.Package == nil || ctx.CurrentModuleName == "" {
		return helpers
	}
	for decl, moduleName := range ctx.Package.MethodDeclModuleNames {
		if moduleName == "" || moduleName == ctx.CurrentModuleName {
			continue
		}
		fn := methodFuncForDecl(decl, typeInfo)
		key := methodOverrideKey(fn)
		if key == "" {
			continue
		}
		if !index.runsForNilReceiver(decl) {
			// As in collectNilPointerReceiverMethodHelpers: nothing about a
			// method of this name from an earlier program carries over.
			delete(nilAwareMethodHelpers, key)
			delete(nilAwareMethodHelperHomes, key)
			continue
		}
		if helpers == nil {
			helpers = make(map[string]string)
		}
		helpers[key] = "crate::" + moduleName + "::" + nilPointerReceiverMethodHelperName(fn)
		nilAwareMethodHelpers[key] = true
	}
	return helpers
}

// nilAwareMethodHelperHome is where the helper of a method that tests its
// receiver for nil is: the package that declares the method, and the
// helper's name there.
type nilAwareMethodHelperHome struct {
	pkgPath    string
	helperName string
}

// nilAwareMethodHelperHomes records each such method of a package already
// translated, which the packages that import it are translated after.
var nilAwareMethodHelperHomes = map[string]nilAwareMethodHelperHome{}

// otherPackageNilAwareMethodHelpers names the helpers of the nil-testing
// methods of other packages by their crates, for a call such as
// empty.Len() on a nil *list.List in the main package.
func otherPackageNilAwareMethodHelpers(ctx *TranspileContext, typeInfo *TypeInfo) map[string]string {
	if ctx.PackageMapping == nil || typeInfo.pkg == nil {
		return nil
	}
	var helpers map[string]string
	for key, home := range nilAwareMethodHelperHomes {
		if home.pkgPath == typeInfo.pkg.Path() {
			continue
		}
		crate := ctx.PackageMapping[home.pkgPath]
		if crate == "" {
			continue
		}
		if helpers == nil {
			helpers = make(map[string]string)
		}
		helpers[key] = crate + "::" + home.helperName
	}
	return helpers
}

// nilAwareMethodHelpers holds the methods whose helper every call on a
// pointer receiver uses, not only a call on a typed nil.
var nilAwareMethodHelpers = map[string]bool{}

// methodIsWrittenForNilReceiver reports whether a method with a pointer
// receiver runs for a nil receiver: it compares the receiver with nil, or it
// never names it, as func (*T) Kind() string { return "t" } does. Go calls
// either on a nil pointer, held directly or in an interface, without a
// panic. Generic receivers are left alone.
func methodIsWrittenForNilReceiver(method *ast.FuncDecl, typeInfo *TypeInfo) bool {
	if method == nil || method.Body == nil || method.Recv == nil || len(method.Recv.List) != 1 {
		return false
	}
	receiver := method.Recv.List[0]
	star, ok := receiver.Type.(*ast.StarExpr)
	if !ok {
		return false
	}
	if _, ok := star.X.(*ast.Ident); !ok {
		return false
	}
	if len(receiver.Names) == 0 || receiver.Names[0] == nil || receiver.Names[0].Name == "_" {
		return true
	}
	if len(receiver.Names) != 1 {
		return false
	}
	receiverObj := typeInfo.info.Defs[receiver.Names[0]]
	if receiverObj == nil {
		return false
	}
	used := false
	ast.Inspect(method.Body, func(node ast.Node) bool {
		if ident, ok := node.(*ast.Ident); ok && typeInfo.info.Uses[ident] == receiverObj {
			used = true
		}
		return !used
	})
	return !used || methodComparesReceiverWithNil(method, typeInfo)
}

// nilAwareMethodIndex decides which methods of a package run for a nil
// receiver. Besides the methods that test the receiver themselves (see
// methodIsWrittenForNilReceiver), a method runs for one when it hands the
// receiver to such a method before anything else reads it: time's
// (*Location).lookup begins l = l.get(), and its String is
// return l.get().name, where get turns a nil *Location into UTC.
type nilAwareMethodIndex struct {
	typeInfo *TypeInfo
	decls    map[*types.Func]*ast.FuncDecl
	decided  map[*ast.FuncDecl]bool
	deciding map[*ast.FuncDecl]bool
}

// newNilAwareMethodIndex indexes the methods of the file being written and
// those of the package's other files.
func newNilAwareMethodIndex(typeInfo *TypeInfo, methods map[string][]*ast.FuncDecl) *nilAwareMethodIndex {
	index := &nilAwareMethodIndex{
		typeInfo: typeInfo,
		decls:    make(map[*types.Func]*ast.FuncDecl),
		decided:  make(map[*ast.FuncDecl]bool),
		deciding: make(map[*ast.FuncDecl]bool),
	}
	add := func(decl *ast.FuncDecl) {
		if fn := methodFuncForDecl(decl, typeInfo); fn != nil {
			index.decls[fn] = decl
		}
	}
	for _, methodList := range methods {
		for _, method := range methodList {
			add(method)
		}
	}
	if ctx := GetTranspileContext(); ctx != nil && ctx.Package != nil {
		for decl := range ctx.Package.MethodDeclModuleNames {
			add(decl)
		}
	}
	return index
}

func (index *nilAwareMethodIndex) runsForNilReceiver(method *ast.FuncDecl) bool {
	if decided, ok := index.decided[method]; ok {
		return decided
	}
	if index.deciding[method] {
		// A method that reaches itself before deciding is not shown to run
		// for nil by that path.
		return false
	}
	index.deciding[method] = true
	result := methodIsWrittenForNilReceiver(method, index.typeInfo) || index.handsReceiverToNilAwareMethod(method)
	delete(index.deciding, method)
	index.decided[method] = result
	return result
}

// handsReceiverToNilAwareMethod reports whether the method's body begins
// recv = recv.M(...), or reads its receiver only to call methods on it, with
// M and those methods running for a nil receiver.
func (index *nilAwareMethodIndex) handsReceiverToNilAwareMethod(method *ast.FuncDecl) bool {
	typeInfo := index.typeInfo
	if method == nil || method.Body == nil || method.Recv == nil || len(method.Recv.List) != 1 {
		return false
	}
	receiver := method.Recv.List[0]
	if len(receiver.Names) != 1 || receiver.Names[0] == nil {
		return false
	}
	star, ok := receiver.Type.(*ast.StarExpr)
	if !ok {
		return false
	}
	if _, ok := star.X.(*ast.Ident); !ok {
		return false
	}
	receiverObj := typeInfo.info.Defs[receiver.Names[0]]
	if receiverObj == nil {
		return false
	}
	isReceiver := func(expr ast.Expr) bool {
		ident, ok := unwrapParens(expr).(*ast.Ident)
		return ok && typeInfo.info.Uses[ident] == receiverObj
	}
	nilAwareCallOnReceiver := func(expr ast.Expr) bool {
		call, ok := unwrapParens(expr).(*ast.CallExpr)
		if !ok {
			return false
		}
		sel, ok := unwrapParens(call.Fun).(*ast.SelectorExpr)
		if !ok || !isReceiver(sel.X) {
			return false
		}
		selection, ok := typeInfo.info.Selections[sel]
		if !ok || selection.Kind() != types.MethodVal || len(selection.Index()) != 1 {
			return false
		}
		fn, ok := selection.Obj().(*types.Func)
		if !ok || !methodHasPointerReceiver(fn) {
			return false
		}
		decl := index.decls[fn]
		return decl != nil && index.runsForNilReceiver(decl)
	}
	if len(method.Body.List) > 0 {
		if assign, ok := method.Body.List[0].(*ast.AssignStmt); ok && assign.Tok == token.ASSIGN && len(assign.Lhs) == 1 && len(assign.Rhs) == 1 && isReceiver(assign.Lhs[0]) && nilAwareCallOnReceiver(assign.Rhs[0]) {
			return true
		}
	}
	// Every read of the receiver is the receiver of a call that runs for
	// nil.
	calledOn := make(map[*ast.Ident]bool)
	ast.Inspect(method.Body, func(node ast.Node) bool {
		if call, ok := node.(*ast.CallExpr); ok && nilAwareCallOnReceiver(call) {
			sel := unwrapParens(call.Fun).(*ast.SelectorExpr)
			calledOn[unwrapParens(sel.X).(*ast.Ident)] = true
		}
		return true
	})
	if len(calledOn) == 0 {
		return false
	}
	onlyCalls := true
	ast.Inspect(method.Body, func(node ast.Node) bool {
		if ident, ok := node.(*ast.Ident); ok && typeInfo.info.Uses[ident] == receiverObj && !calledOn[ident] {
			onlyCalls = false
		}
		return onlyCalls
	})
	return onlyCalls
}

// methodComparesReceiverWithNil reports whether a method with a pointer
// receiver compares the receiver with nil in its body, outside a function
// literal. Generic receivers are left alone.
func methodComparesReceiverWithNil(method *ast.FuncDecl, typeInfo *TypeInfo) bool {
	if method == nil || method.Body == nil || method.Recv == nil || len(method.Recv.List) != 1 {
		return false
	}
	receiver := method.Recv.List[0]
	if len(receiver.Names) != 1 || receiver.Names[0] == nil || receiver.Names[0].Name == "_" {
		return false
	}
	star, ok := receiver.Type.(*ast.StarExpr)
	if !ok {
		return false
	}
	if _, ok := star.X.(*ast.Ident); !ok {
		return false
	}
	receiverObj := typeInfo.info.Defs[receiver.Names[0]]
	if receiverObj == nil {
		return false
	}
	// A local the receiver is copied into, as cur in for cur := n; cur !=
	// nil; cur = cur.Next, holds the same pointer: comparing it with nil
	// tests the receiver too.
	aliases := map[types.Object]bool{receiverObj: true}
	for changed := true; changed; {
		changed = false
		ast.Inspect(method.Body, func(node ast.Node) bool {
			if _, ok := node.(*ast.FuncLit); ok {
				return false
			}
			assign, ok := node.(*ast.AssignStmt)
			if !ok || len(assign.Lhs) != len(assign.Rhs) {
				return true
			}
			for i, rhs := range assign.Rhs {
				ident, ok := unwrapParens(rhs).(*ast.Ident)
				if !ok || !aliases[typeInfo.info.Uses[ident]] {
					continue
				}
				lhs, ok := assign.Lhs[i].(*ast.Ident)
				if !ok {
					continue
				}
				obj := typeInfo.info.Defs[lhs]
				if obj == nil {
					obj = typeInfo.info.Uses[lhs]
				}
				if local, ok := obj.(*types.Var); ok && !aliases[local] && local.Parent() != nil && local.Parent() != local.Pkg().Scope() {
					aliases[local] = true
					changed = true
				}
			}
			return true
		})
	}
	isReceiver := func(expr ast.Expr) bool {
		ident, ok := unwrapParens(expr).(*ast.Ident)
		return ok && aliases[typeInfo.info.Uses[ident]]
	}
	isNil := func(expr ast.Expr) bool {
		ident, ok := unwrapParens(expr).(*ast.Ident)
		if !ok || ident.Name != "nil" {
			return false
		}
		_, isNilObj := typeInfo.info.Uses[ident].(*types.Nil)
		return isNilObj
	}
	found := false
	ast.Inspect(method.Body, func(node ast.Node) bool {
		if found {
			return false
		}
		if _, ok := node.(*ast.FuncLit); ok {
			return false
		}
		binary, ok := node.(*ast.BinaryExpr)
		if !ok || (binary.Op != token.EQL && binary.Op != token.NEQ) {
			return true
		}
		if (isReceiver(binary.X) && isNil(binary.Y)) || (isNil(binary.X) && isReceiver(binary.Y)) {
			found = true
			return false
		}
		return true
	})
	return found
}

// isPointerReceiverExprMethodCall reports whether a call of a method that
// tests its receiver for nil is made on a value of pointer type, which may
// be nil.
func isPointerReceiverExprMethodCall(typeInfo *TypeInfo, sel *ast.SelectorExpr, method *types.Func) bool {
	if !methodHasPointerReceiver(method) || sel == nil || !nilAwareMethodHelpers[methodOverrideKey(method)] {
		return false
	}
	// The receiver of the method being written is not nil, and it is not
	// a handle that the helper could take.
	if ident, ok := unwrapParens(sel.X).(*ast.Ident); ok && isCurrentReceiverIdent(ident) {
		return false
	}
	// A method promoted from an embedded field has that field as its
	// receiver, not the pointer the call is made on.
	if selection, ok := typeInfo.info.Selections[sel]; ok && len(selection.Index()) != 1 {
		return false
	}
	receiverType := typeInfo.GetType(sel.X)
	if receiverType == nil {
		return false
	}
	_, ok := types.Unalias(receiverType).(*types.Pointer)
	return ok
}

func selectedMethodFuncFromTypeInfo(typeInfo *TypeInfo, sel *ast.SelectorExpr) *types.Func {
	if typeInfo == nil || typeInfo.info == nil || sel == nil {
		return nil
	}
	if selection, ok := typeInfo.info.Selections[sel]; ok && selection.Kind() != types.FieldVal {
		if fn, ok := selection.Obj().(*types.Func); ok {
			return fn
		}
	}
	if sel.Sel != nil {
		if fn, ok := typeInfo.GetObject(sel.Sel).(*types.Func); ok {
			return fn
		}
	}
	return nil
}

func isTypedNilPointerReceiverMethodCall(typeInfo *TypeInfo, sel *ast.SelectorExpr, method *types.Func) bool {
	if !methodHasPointerReceiver(method) || sel == nil {
		return false
	}
	call, ok := unwrapParens(sel.X).(*ast.CallExpr)
	if !ok || len(call.Args) != 1 || !typeInfo.IsTypeConversion(call) {
		return false
	}
	nilArg, ok := unwrapParens(call.Args[0]).(*ast.Ident)
	if !ok || nilArg.Name != "nil" {
		return false
	}
	callType := typeInfo.GetType(call)
	if callType == nil {
		return false
	}
	_, ok = types.Unalias(callType).Underlying().(*types.Pointer)
	return ok
}

func methodHasPointerReceiver(method *types.Func) bool {
	if method == nil {
		return false
	}
	sig, ok := method.Type().(*types.Signature)
	if !ok || sig.Recv() == nil {
		return false
	}
	_, ok = types.Unalias(sig.Recv().Type()).(*types.Pointer)
	return ok
}

func nilPointerReceiverMethodHelperName(method *types.Func) string {
	receiverName := "receiver"
	collides := false
	if sig, ok := method.Type().(*types.Signature); ok && sig.Recv() != nil {
		receiverType := types.Unalias(sig.Recv().Type())
		if pointer, ok := receiverType.(*types.Pointer); ok {
			receiverType = types.Unalias(pointer.Elem())
		}
		receiverName = goTypesTypeToRust(receiverType)
		// The name is the same from every module of the package.
		head := receiverName
		if generic := strings.Index(head, "<"); generic >= 0 {
			head = head[:generic]
		}
		if path := strings.LastIndex(head, "::"); path >= 0 {
			receiverName = receiverName[path+2:]
		}
		if named, ok := receiverType.(*types.Named); ok {
			collides = unexportedTypeNameCollidesByCase(named.Obj())
		}
	}
	receiverFragment := rustIdentFragment(receiverName)
	if collides {
		// e beside E: the unexported type's helpers take a suffix, as a
		// field that collides by case does (#387).
		receiverFragment += "__lower"
	}
	return "__go_nil_recv_" + receiverFragment + "_" + rustIdentFragment(rustMethodNameForTypesFunc(method))
}

// unexportedTypeNameCollidesByCase reports whether obj is an unexported
// package-level type whose name is another type's of the package but for
// case, as e is E's, so the two would have the same snake_case name.
func unexportedTypeNameCollidesByCase(obj *types.TypeName) bool {
	if obj == nil || obj.Exported() || obj.Pkg() == nil || obj.Parent() != obj.Pkg().Scope() {
		return false
	}
	fragment := rustIdentFragment(obj.Name())
	scope := obj.Pkg().Scope()
	for _, name := range scope.Names() {
		if name == obj.Name() {
			continue
		}
		if _, ok := scope.Lookup(name).(*types.TypeName); ok && rustIdentFragment(name) == fragment {
			return true
		}
	}
	return false
}

func rustIdentFragment(name string) string {
	snake := ToSnakeCase(name)
	var out strings.Builder
	for _, r := range snake {
		if r >= 'a' && r <= 'z' || r >= 'A' && r <= 'Z' || r >= '0' && r <= '9' || r == '_' {
			out.WriteRune(r)
		} else {
			out.WriteByte('_')
		}
	}
	fragment := out.String()
	if fragment == "" {
		return "value"
	}
	if fragment[0] >= '0' && fragment[0] <= '9' {
		return "_" + fragment
	}
	return fragment
}

func writeNilPointerReceiverMethodCall(out *strings.Builder, sel *ast.SelectorExpr, call *ast.CallExpr) bool {
	typeInfo := GetTypeInfo()
	if typeInfo == nil || len(currentNilPointerReceiverMethodHelpers) == 0 {
		return false
	}
	method := selectedMethodFuncFromTypeInfo(typeInfo, sel)
	key := methodOverrideKey(method)
	helperName, ok := currentNilPointerReceiverMethodHelpers[key]
	if !ok {
		return false
	}
	typedNil := isTypedNilPointerReceiverMethodCall(typeInfo, sel, method)
	if !typedNil && !isPointerReceiverExprMethodCall(typeInfo, sel, method) {
		return false
	}

	out.WriteString(helperName)
	out.WriteString("(")
	if typedNil || !writePointerHandleCallArgument(out, sel.X, typeInfo.GetType(sel.X)) {
		TranspileExpression(out, sel.X)
	}
	var args strings.Builder
	if !writeMethodCallArguments(&args, sel, call, IsExternalStdlibSelectorMethod(sel), methodCallUsesBareArguments(sel)) {
		for i, arg := range call.Args {
			if i > 0 {
				args.WriteString(", ")
			}
			writeRegularMethodCallArgument(&args, sel, call, arg, i)
		}
	}
	if args.Len() > 0 {
		out.WriteString(", ")
		out.WriteString(args.String())
	}
	out.WriteString(")")
	return true
}

func writeNilPointerReceiverMethodHelpers(out *strings.Builder, first *bool, helpers map[string]string, methods map[string][]*ast.FuncDecl, fileSet *token.FileSet, comments []*ast.CommentGroup) {
	if len(helpers) == 0 || len(methods) == 0 {
		return
	}

	methodDecls := make(map[string]*ast.FuncDecl)
	for _, methodList := range methods {
		for _, method := range methodList {
			key := methodOverrideKey(methodFuncForDecl(method, GetTypeInfo()))
			if key != "" {
				methodDecls[key] = method
			}
		}
	}

	keys := make([]string, 0, len(helpers))
	for key := range helpers {
		if methodDecls[key] != nil {
			keys = append(keys, key)
		}
	}
	sort.Strings(keys)

	for _, key := range keys {
		method := methodDecls[key]
		if method == nil || isPrunedSourceDecl(method.Name) {
			continue
		}
		if !*first {
			out.WriteString("\n\n")
		}
		*first = false
		TranspileFunction(out, nilPointerReceiverSyntheticFunc(method, helpers[key]), fileSet, comments)
	}
}

func nilPointerReceiverSyntheticFunc(method *ast.FuncDecl, helperName string) *ast.FuncDecl {
	syntheticType := *method.Type
	params := make([]*ast.Field, 0, 1)
	if method.Recv != nil && len(method.Recv.List) > 0 {
		receiver := method.Recv.List[0]
		name := "__recv"
		if len(receiver.Names) > 0 && receiver.Names[0] != nil && receiver.Names[0].Name != "" {
			name = receiver.Names[0].Name
		}
		params = append(params, &ast.Field{
			Names: []*ast.Ident{ast.NewIdent(name)},
			Type:  receiver.Type,
		})
	}
	if method.Type.Params != nil {
		params = append(params, method.Type.Params.List...)
	}
	syntheticType.Params = &ast.FieldList{List: params}
	synthetic := &ast.FuncDecl{
		Name: ast.NewIdent(helperName),
		Type: &syntheticType,
		Body: method.Body,
	}
	nilPointerReceiverSyntheticOrigins[synthetic] = method
	return synthetic
}

// nilPointerReceiverSyntheticOrigins maps each synthetic nil-receiver helper
// to the method it was made from. The helper has no types.Object of its own,
// so facts about its results (such as a pointer result being a GoPtr) are
// those of the method.
var nilPointerReceiverSyntheticOrigins = map[*ast.FuncDecl]*ast.FuncDecl{}

func nilPointerReceiverSyntheticOrigin(fn *ast.FuncDecl) (*ast.FuncDecl, bool) {
	method, ok := nilPointerReceiverSyntheticOrigins[fn]
	return method, ok && method != nil
}
