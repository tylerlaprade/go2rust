package main

import (
	"fmt"
	"go/ast"
	"go/parser"
	"go/token"
	"go/types"
	"slices"
	"sort"
	"strconv"
	"strings"
)

// These maps track the names and types of special variables that shouldn't be unwrapped
var rangeLoopVars = make(map[string]string)
var rangeLoopVarGoTypes = make(map[string]types.Type)
var localRangeElemRustTypes = make(map[string]string)
var localCollectionKinds = make(map[string]string)
var localMapKeyRustTypes = make(map[string]string)
var localMapValueRustTypes = make(map[string]string)
var localMapValueKeepHandle = make(map[string]bool)
var localZeroMapVars = make(map[string]bool)
var localConstants = make(map[string]string)
var packageConstants = make(map[string]string)
var packageConstantTypeNames = make(map[string]string)

// localInterfaces tracks locally-defined interface type names (inside functions)
var localInterfaces = make(map[string]bool)

// currentReceiver tracks the current method receiver name for self translation
var currentReceiver string

// currentReceiverObject tracks the go/types object for the current method
// receiver. Locals can legally shadow the receiver name, so name matching alone
// is not sufficient when type information is available.
var currentReceiverObject types.Object

// currentReceiverType tracks the type of the current method receiver
var currentReceiverType string

// currentReceiverRustAlias tracks a mutable Rust local copy used when a Go
// receiver is reassigned inside its method body.
var currentReceiverRustAlias string

// currentReceiverRustAliasIsPointerHandle records the narrow case where the
// reassigned receiver must remain nil-able because the Go method compares it
// against nil.
var currentReceiverRustAliasIsPointerHandle bool

// currentReceiverRustAliasIsGoPtr records reassigned receivers that must preserve
// Go pointer identity because they receive GoPtr values.
var currentReceiverRustAliasIsGoPtr bool
var currentReceiverRustAliasGoPtrInfo goPtrResultInfo

// currentTypeMethods tracks the current impl block's method set for receiver self-call analysis
var currentTypeMethods = []*ast.FuncDecl{}

// currentFunctionHasDefer tracks if the current function has defer statements
var currentFunctionHasDefer bool

// currentFunctionBodyLbrace records the position of the current function body's
// opening brace. Names declared at positions greater than this are body locals;
// names declared earlier (params, receivers, outer scopes) are not. We need
// this distinction because tail-expression temporaries outlive `let`-declared
// locals but drop before parameters.
var currentFunctionBodyLbrace token.Pos

// currentFunctionBody is the body of the function being written, for
// questions about the whole body such as whether it reassigns a parameter.
var currentFunctionBody *ast.BlockStmt

// activeMutexGuards tracks sync.Mutex Lock statement guards by receiver syntax
// so a direct Unlock statement can drop the matching Rust guard at that point.
var activeMutexGuards = make(map[string]string)

var currentLoopDepth int

// enterClosureBody starts a function literal's body outside any loop: a
// loop around the literal does not run its body, so a Lock in it takes a
// guard, as in a function's own body. It returns the function that restores
// the loop depth.
func enterClosureBody() func() {
	oldLoopDepth := currentLoopDepth
	currentLoopDepth = 0
	// A loop of the enclosing function is not the literal's to break or
	// continue.
	oldContinueTargets := continueTargetStack
	continueTargetStack = nil
	oldBreakTargets := breakTargetStack
	breakTargetStack = nil
	return func() {
		currentLoopDepth = oldLoopDepth
		continueTargetStack = oldContinueTargets
		breakTargetStack = oldBreakTargets
	}
}

// currentCaptureRenames tracks variable renames for captured variables in closures
var currentCaptureRenames map[string]string

// forceInnerFuncLitCaptureClones tells function literals to clone existing
// statement-level capture clones before moving them into the closure.
var forceInnerFuncLitCaptureClones bool

// forceInnerFuncLitCaptureCloneNames narrows forced inner clones to the named
// captures when non-nil.
var forceInnerFuncLitCaptureCloneNames map[string]bool

func snapshotCaptureRenames() map[string]string {
	if currentCaptureRenames == nil {
		return nil
	}
	snapshot := make(map[string]string, len(currentCaptureRenames))
	for name, renamed := range currentCaptureRenames {
		snapshot[name] = renamed
	}
	return snapshot
}

// statementPreprocessor analyzes statements for closure captures
var statementPreprocessor *StatementPreprocessor

// pendingLoopLabel is set by LabeledStmt and consumed by ForStmt/RangeStmt
var pendingLoopLabel string

// breakTargetStack tracks synthetic Rust labels for unlabeled Go breaks whose
// nearest breakable construct is not represented by a Rust loop.
var breakTargetStack []string

// switchBreakLabelCounter generates unique labels for switch one-shot loops.
var switchBreakLabelCounter int

// hasInitFunction tracks whether the current file has an init() function
var hasInitFunction bool

// labeledLoopPost maps loop labels to their ForStmt Post statements.
// Used to emit the post-statement before `continue 'label` in Rust,
// since Go's `continue label` executes the post-statement but Rust's doesn't.
var labeledLoopPost = make(map[string]ast.Stmt)

// forPostStack tracks the nearest loop's post statement for unlabeled
// continues. forPostHasPostStack mirrors loop nesting so nil post statements
// do not need an interface-valued sentinel.
var forPostStack []ast.Stmt
var forPostHasPostStack []bool

// interfaceTypes tracks which type names are interfaces
var interfaceTypes = make(map[string]bool)

// typeDefinitions tracks which types are type definitions (not aliases)
var typeDefinitions = make(map[string]string) // maps type name to underlying type

// typeDefinitionUnderlyingTypes tracks the immediate RHS type for type definitions.
var typeDefinitionUnderlyingTypes = make(map[string]types.Type)

// typeAliases tracks which types are type aliases
var typeAliases = make(map[string]bool)

// bareStructAliases tracks local struct type aliases emitted as bare Rust
// aliases to generated anonymous struct types.
var bareStructAliases = make(map[string]bool)

// functionTypeAliases tracks named Go function types that are emitted as Rust aliases.
var functionTypeAliases = make(map[string]bool)

// comparableStructTypes tracks named structs that appear in == or != expressions.
var comparableStructTypes = make(map[string]bool)

// localInterfaceEqualityTypes tracks local interfaces used in ==, !=, or
// slices.Contains comparisons in the current file.
var localInterfaceEqualityTypes = make(map[string]bool)

// goPackageImports tracks imported Go packages for the current file
// map[alias]packagePath (alias can be empty for default)
var goPackageImports = make(map[string]string)

// externalPackages tracks external (non-stdlib) package imports
var externalPackages = make(map[string]bool)

// SetPackageImports sets the package imports for the current transpilation
func SetPackageImports(imports map[string]string) {
	goPackageImports = imports
	externalPackages = make(map[string]bool)
	// Also track external packages
	for _, path := range imports {
		if !isStdlibPackage(path) {
			externalPackages[path] = true
		}
	}
	if currentContext != nil && currentContext.Package != nil {
		currentContext.Package.GoPackageImports = goPackageImports
		currentContext.Package.ExternalPackages = externalPackages
	}
}

// structDefs tracks struct definitions and their fields
type StructDef struct {
	Fields            map[string]string // field name -> field type
	FieldTypes        map[string]ast.Expr
	FieldTags         map[string]string
	FieldOrder        []string
	EmbeddedTypes     []string        // list of embedded type names
	ASTType           *ast.StructType // original AST type for zero-value generation
	EmbedsError       bool            // true when the struct embeds the predeclared error interface
	PhantomTypeParams []string
}

var structDefs = make(map[string]*StructDef)

type transpileFileAnalysis struct {
	comparableStructTypes         map[string]bool
	mapKeyStructTypes             map[string]bool
	pointerComparablePointees     map[string]bool
	localInterfaceEqualityTypes   map[string]bool
	localInterfaceMapKeyTypes     map[string]bool
	functionLocalInterfaces       map[string]*ast.InterfaceType
	importedInterfaceImpls        map[string]map[string]*types.Interface
	importedPointerInterfaceImpls map[string]map[string]*types.Interface
	externalLocalInterfaceArgs    []externalLocalInterfaceArg
	typeAssertExprs               []*ast.TypeAssertExpr
	callExprs                     []*ast.CallExpr
	typeSwitchStmts               []*ast.TypeSwitchStmt
	comparedAnonymousStructs      []*types.Struct
}

func newTranspileFileAnalysis() *transpileFileAnalysis {
	return &transpileFileAnalysis{
		comparableStructTypes:         make(map[string]bool),
		mapKeyStructTypes:             make(map[string]bool),
		pointerComparablePointees:     make(map[string]bool),
		localInterfaceEqualityTypes:   make(map[string]bool),
		localInterfaceMapKeyTypes:     make(map[string]bool),
		functionLocalInterfaces:       make(map[string]*ast.InterfaceType),
		importedInterfaceImpls:        make(map[string]map[string]*types.Interface),
		importedPointerInterfaceImpls: make(map[string]map[string]*types.Interface),
	}
}

func analyzeTranspileFile(file *ast.File, mapKeyTypeInfo *TypeInfo) *transpileFileAnalysis {
	return analyzeTranspileFiles([]*ast.File{file}, mapKeyTypeInfo)
}

func analyzeTranspileFiles(files []*ast.File, mapKeyTypeInfo *TypeInfo) *transpileFileAnalysis {
	analysis := newTranspileFileAnalysis()
	typeInfo := GetTypeInfo()
	definedTypeDeclaredTypes = collectDefinedTypeDeclaredTypes(files, mapKeyTypeInfo)
	for _, file := range files {
		analysis.inspect(file, typeInfo, mapKeyTypeInfo)
	}
	analysis.recordPointerComparablePointees(typeInfo)
	analysis.recordImportedOrderedConstraintImpls(typeInfo)
	analysis.recordImportedInterfaceImplsFromPackageImports(typeInfo)
	return analysis
}

func (analysis *transpileFileAnalysis) recordPointerComparablePointees(typeInfo *TypeInfo) {
	if analysis == nil || typeInfo == nil || typeInfo.info == nil {
		return
	}
	for _, instance := range typeInfo.info.Instances {
		if instance.TypeArgs == nil {
			continue
		}
		for i := 0; i < instance.TypeArgs.Len(); i++ {
			ptr, ok := types.Unalias(instance.TypeArgs.At(i)).(*types.Pointer)
			if !ok {
				continue
			}
			markPointerComparablePointee(analysis.pointerComparablePointees, ptr.Elem())
		}
	}
}

func (analysis *transpileFileAnalysis) inspect(file *ast.File, typeInfo *TypeInfo, mapKeyTypeInfo *TypeInfo) {
	if file == nil {
		return
	}
	var stack []ast.Node
	funcDeclDepth := 0
	ast.Inspect(file, func(node ast.Node) bool {
		if node == nil {
			if len(stack) > 0 {
				popped := stack[len(stack)-1]
				stack = stack[:len(stack)-1]
				if _, ok := popped.(*ast.FuncDecl); ok {
					funcDeclDepth--
				}
			}
			return true
		}
		stack = append(stack, node)
		if _, ok := node.(*ast.FuncDecl); ok {
			funcDeclDepth++
		}

		switch n := node.(type) {
		case *ast.BinaryExpr:
			analysis.inspectBinaryExpr(n, typeInfo)
		case *ast.SwitchStmt:
			if n.Tag != nil && typeInfo != nil && typeInfo.info != nil && switchComparesInterfaceValues(typeInfo.info, n) {
				markBoxableComparableStructs(analysis.comparableStructTypes, typeInfo.pkg)
				analysis.markBoxableLocalComparableStructs(typeInfo)
			}
		case *ast.MapType:
			analysis.inspectMapType(n, typeInfo, mapKeyTypeInfo)
		case *ast.CallExpr:
			analysis.inspectCallExpr(n, typeInfo)
			analysis.callExprs = append(analysis.callExprs, n)
		case *ast.CompositeLit:
			analysis.inspectCompositeLit(n, typeInfo)
		case *ast.ReturnStmt:
			analysis.inspectReturnStmt(n, enclosingFuncType(stack), typeInfo)
		case *ast.GenDecl:
			if funcDeclDepth > 0 {
				analysis.inspectFunctionGenDecl(n)
			}
			// var x Iface = dep.T{} gives a local interface a value of a
			// type another package declares, in a function as at the top
			// level.
			analysis.inspectPackageGenDecl(n, typeInfo)
		case *ast.AssignStmt:
			analysis.inspectAssignStmt(n, typeInfo)
		case *ast.SendStmt:
			if typeInfo != nil {
				if ch, ok := coreUnderlyingType(typeInfo.GetType(n.Chan)).(*types.Chan); ok {
					analysis.recordExternalLocalInterfaceArg(ch.Elem(), typeInfo.GetType(n.Value))
				}
			}
		case *ast.TypeAssertExpr:
			analysis.typeAssertExprs = append(analysis.typeAssertExprs, n)
		case *ast.TypeSwitchStmt:
			analysis.typeSwitchStmts = append(analysis.typeSwitchStmts, n)
		}
		return true
	})
}

func (analysis *transpileFileAnalysis) inspectCompositeLit(lit *ast.CompositeLit, typeInfo *TypeInfo) {
	if lit == nil || typeInfo == nil {
		return
	}
	litType := typeInfo.GetType(lit)
	if litType == nil {
		return
	}
	structType, ok := types.Unalias(litType).Underlying().(*types.Struct)
	if !ok {
		return
	}

	positionalIndex := 0
	for _, elt := range lit.Elts {
		if kv, ok := elt.(*ast.KeyValueExpr); ok {
			fieldType := structFieldTypeForCompositeKey(kv.Key, typeInfo)
			analysis.recordImportedInterfaceImpl(fieldType, kv.Value, typeInfo)
			continue
		}
		if positionalIndex < structType.NumFields() {
			analysis.recordImportedInterfaceImpl(structType.Field(positionalIndex).Type(), elt, typeInfo)
		}
		positionalIndex++
	}
}

func structFieldTypeForCompositeKey(key ast.Expr, typeInfo *TypeInfo) types.Type {
	ident, ok := key.(*ast.Ident)
	if !ok || typeInfo == nil || typeInfo.info == nil {
		return nil
	}
	field, ok := typeInfo.info.Uses[ident].(*types.Var)
	if !ok || field == nil {
		return nil
	}
	return field.Type()
}

func enclosingFuncType(stack []ast.Node) *ast.FuncType {
	for i := len(stack) - 1; i >= 0; i-- {
		switch n := stack[i].(type) {
		case *ast.FuncDecl:
			return n.Type
		case *ast.FuncLit:
			return n.Type
		}
	}
	return nil
}

func (analysis *transpileFileAnalysis) inspectPackageGenDecl(genDecl *ast.GenDecl, typeInfo *TypeInfo) {
	if genDecl.Tok != token.VAR || typeInfo == nil || typeInfo.info == nil {
		return
	}
	for _, spec := range genDecl.Specs {
		valueSpec, ok := spec.(*ast.ValueSpec)
		if !ok {
			continue
		}
		for i, name := range valueSpec.Names {
			if i >= len(valueSpec.Values) {
				continue
			}
			obj, ok := typeInfo.info.Defs[name].(*types.Var)
			if !ok || obj.Type() == nil {
				continue
			}
			value := valueSpec.Values[i]
			analysis.recordExternalLocalInterfaceArg(obj.Type(), typeInfo.GetType(value))
		}
	}
}

// inspectAssignStmt records a value of another package's type assigned to
// a variable, field or element of a local interface type, x = &dep.T{}.
func (analysis *transpileFileAnalysis) inspectAssignStmt(assign *ast.AssignStmt, typeInfo *TypeInfo) {
	if assign == nil || typeInfo == nil || typeInfo.info == nil || len(assign.Lhs) != len(assign.Rhs) {
		return
	}
	if assign.Tok != token.ASSIGN && assign.Tok != token.DEFINE {
		return
	}
	for i, lhs := range assign.Lhs {
		if ident, ok := lhs.(*ast.Ident); ok && (ident.Name == "_" || assign.Tok == token.DEFINE && typeInfo.info.Defs[ident] != nil) {
			continue
		}
		analysis.recordExternalLocalInterfaceArg(typeInfo.GetType(lhs), typeInfo.GetType(assign.Rhs[i]))
	}
}

func (analysis *transpileFileAnalysis) inspectBinaryExpr(expr *ast.BinaryExpr, typeInfo *TypeInfo) {
	if typeInfo == nil || expr.Op != token.EQL && expr.Op != token.NEQ {
		return
	}
	if typeInfo.info != nil && comparesInterfaceValues(typeInfo.info, expr.X, expr.Y) {
		markBoxableComparableStructs(analysis.comparableStructTypes, typeInfo.pkg)
		analysis.markBoxableLocalComparableStructs(typeInfo)
	}
	markComparableStructType(analysis.comparableStructTypes, typeInfo.GetType(expr.X))
	markComparableStructType(analysis.comparableStructTypes, typeInfo.GetType(expr.Y))
	analysis.markComparedAnonymousStruct(typeInfo.GetType(expr.X), typeInfo)
	analysis.markComparedAnonymousStruct(typeInfo.GetType(expr.Y), typeInfo)
	if name, ok := localNamedInterfaceTypeNameFromTypes(typeInfo.GetType(expr.X)); ok {
		analysis.localInterfaceEqualityTypes[name] = true
	}
	if name, ok := localNamedInterfaceTypeNameFromTypes(typeInfo.GetType(expr.Y)); ok {
		analysis.localInterfaceEqualityTypes[name] = true
	}
}

func (analysis *transpileFileAnalysis) inspectMapType(mapType *ast.MapType, typeInfo *TypeInfo, mapKeyTypeInfo *TypeInfo) {
	markMapKeyStructType(analysis.comparableStructTypes, mapKeyTypeFromMapType(typeInfo, mapType), typeInfo)
	markMapKeyStructType(analysis.mapKeyStructTypes, mapKeyTypeFromMapType(mapKeyTypeInfo, mapType), mapKeyTypeInfo)
	if key := mapKeyTypeFromMapType(typeInfo, mapType); key != nil && isEmptyInterfaceType(key) {
		// A map[any]V keys by the value the interface holds, which can be
		// any comparable struct the package boxes: each needs the equality
		// and the order a key of its own type has (#440).
		markBoxableMapKeyStructs(analysis.comparableStructTypes, typeInfo)
		markBoxableMapKeyStructs(analysis.mapKeyStructTypes, mapKeyTypeInfo)
	}
	markLocalInterfaceMapKeyType(analysis.localInterfaceMapKeyTypes, mapKeyTypeFromMapType(typeInfo, mapType))
	// A map compares its keys: an unnamed struct key needs equality (#326).
	if key := mapKeyTypeFromMapType(typeInfo, mapType); key != nil {
		if _, unnamed := types.Unalias(key).(*types.Struct); unnamed {
			analysis.markComparedAnonymousStruct(key, typeInfo)
		}
	}
}

func (analysis *transpileFileAnalysis) inspectCallExpr(call *ast.CallExpr, typeInfo *TypeInfo) {
	if typeInfo == nil || typeInfo.info == nil {
		return
	}
	if isSlicesContainsCall(call) && len(call.Args) >= 2 {
		if name, ok := localInterfaceSliceElemName(typeInfo.GetType(call.Args[0])); ok {
			analysis.localInterfaceEqualityTypes[name] = true
		}
	}
	for i, arg := range call.Args {
		paramType := callParamTypeFromTypeInfo(call, i)
		argType := typeInfo.GetType(arg)
		analysis.recordImportedInterfaceImpl(paramType, arg, typeInfo)
		analysis.recordExternalLocalInterfaceArg(paramType, argType)
		if sel, ok := call.Fun.(*ast.SelectorExpr); ok {
			methodParamType := selectedMethodParamType(sel, i)
			analysis.recordImportedInterfaceImpl(methodParamType, arg, typeInfo)
			analysis.recordExternalLocalInterfaceArg(methodParamType, argType)
		}
	}
}

func (analysis *transpileFileAnalysis) inspectReturnStmt(ret *ast.ReturnStmt, fnType *ast.FuncType, typeInfo *TypeInfo) {
	if ret == nil || fnType == nil || typeInfo == nil || typeInfo.info == nil {
		return
	}
	if len(ret.Results) == 1 && fnHasMultipleResultSlots(fnType) {
		call, ok := ret.Results[0].(*ast.CallExpr)
		if ok && callReturnsMultipleResults(call) {
			sig, ok := callSignatureFromTypeInfo(call)
			if !ok || sig.Results() == nil {
				return
			}
			results := sig.Results()
			for i := 0; i < results.Len(); i++ {
				expected := expectedTypeFromParamExpr(returnResultTypeExpr(fnType, i))
				analysis.recordImportedInterfaceImplForType(expected, results.At(i).Type())
				analysis.recordExternalLocalInterfaceArg(expected, results.At(i).Type())
			}
			return
		}
	}
	for i, result := range ret.Results {
		expected := expectedTypeFromParamExpr(returnResultTypeExpr(fnType, i))
		analysis.recordImportedInterfaceImpl(expected, result, typeInfo)
		analysis.recordExternalLocalInterfaceArg(expected, typeInfo.GetType(result))
	}
}

func (analysis *transpileFileAnalysis) inspectFunctionGenDecl(genDecl *ast.GenDecl) {
	if genDecl.Tok != token.TYPE {
		return
	}
	for _, spec := range genDecl.Specs {
		typeSpec, ok := spec.(*ast.TypeSpec)
		if !ok {
			continue
		}
		if iface, ok := typeSpec.Type.(*ast.InterfaceType); ok {
			analysis.functionLocalInterfaces[typeSpec.Name.Name] = iface
		}
	}
}

func (analysis *transpileFileAnalysis) recordImportedInterfaceImpl(expected types.Type, arg ast.Expr, typeInfo *TypeInfo) {
	if arg == nil || typeInfo == nil {
		return
	}
	analysis.recordImportedInterfaceImplForType(expected, typeInfo.GetType(arg))
}

func (analysis *transpileFileAnalysis) recordImportedInterfaceImplForType(expected, argType types.Type) {
	if expected == nil || argType == nil {
		return
	}
	ifaceName, ifaceType, ok := importedTranspiledInterfaceFromType(expected)
	if !ok {
		return
	}
	if !types.Implements(argType, ifaceType) {
		return
	}
	named, isPointer, ok := currentPackageConcreteNamedTypeForm(argType)
	if !ok {
		return
	}
	typeName := named.Obj().Name()
	if !isPointer {
		analysis.recordImportedInterfaceImplByName(typeName, ifaceName, ifaceType)
		analysis.recordImportedEmbeddedInterfaceImpls(typeName, ifaceType)
		return
	}
	ifaceType.Complete()
	if types.Implements(named, ifaceType) {
		analysis.recordImportedInterfaceImplByName(typeName, ifaceName, ifaceType)
	}
	analysis.recordImportedEmbeddedInterfaceImplsForConcrete(typeName, named, ifaceType)
	analysis.recordImportedPointerInterfaceImplByName(typeName, ifaceName, ifaceType)
	analysis.recordImportedPointerEmbeddedInterfaceImpls(typeName, ifaceType)
}

func (analysis *transpileFileAnalysis) recordImportedInterfaceImplsFromPackageImports(typeInfo *TypeInfo) {
	if analysis == nil || typeInfo == nil || typeInfo.pkg == nil || typeInfo.pkg.Scope() == nil {
		return
	}
	var concreteTypes []*types.Named
	scope := typeInfo.pkg.Scope()
	for _, name := range scope.Names() {
		obj, ok := scope.Lookup(name).(*types.TypeName)
		if !ok {
			continue
		}
		named, ok := types.Unalias(obj.Type()).(*types.Named)
		if !ok || named.Obj() == nil {
			continue
		}
		if _, ok := named.Underlying().(*types.Interface); ok {
			continue
		}
		if sourceMappedDeclIsPruned(named.Obj()) {
			continue
		}
		concreteTypes = append(concreteTypes, named)
	}
	if len(concreteTypes) == 0 {
		return
	}
	for _, importedPkg := range typeInfo.pkg.Imports() {
		if importedPkg == nil || importedPkg.Scope() == nil {
			continue
		}
		for _, name := range importedPkg.Scope().Names() {
			obj, ok := importedPkg.Scope().Lookup(name).(*types.TypeName)
			if !ok {
				continue
			}
			ifaceNamed, ok := types.Unalias(obj.Type()).(*types.Named)
			if !ok {
				continue
			}
			ifaceName, ifaceType, ok := importedTranspiledInterfaceFromType(ifaceNamed)
			if !ok {
				continue
			}
			ifaceType.Complete()
			for _, concrete := range concreteTypes {
				typeName := concrete.Obj().Name()
				if types.Implements(concrete, ifaceType) {
					analysis.recordImportedInterfaceImplByName(typeName, ifaceName, ifaceType)
					analysis.recordImportedEmbeddedInterfaceImpls(typeName, ifaceType)
				}
				if types.Implements(types.NewPointer(concrete), ifaceType) {
					analysis.recordImportedEmbeddedInterfaceImplsForConcrete(typeName, concrete, ifaceType)
					analysis.recordImportedPointerInterfaceImplByName(typeName, ifaceName, ifaceType)
					analysis.recordImportedPointerEmbeddedInterfaceImpls(typeName, ifaceType)
				}
			}
		}
	}
}

func (analysis *transpileFileAnalysis) recordImportedInterfaceImplByName(typeName, ifaceName string, ifaceType *types.Interface) {
	if typeName == "" || ifaceName == "" || ifaceType == nil {
		return
	}
	if analysis.importedInterfaceImpls[typeName] == nil {
		analysis.importedInterfaceImpls[typeName] = make(map[string]*types.Interface)
	}
	analysis.importedInterfaceImpls[typeName][ifaceName] = ifaceType
}

func (analysis *transpileFileAnalysis) recordImportedEmbeddedInterfaceImpls(typeName string, ifaceType *types.Interface) {
	if ifaceType == nil {
		return
	}
	for i := 0; i < ifaceType.NumEmbeddeds(); i++ {
		embeddedName, embeddedIface, ok := importedTranspiledInterfaceFromType(ifaceType.EmbeddedType(i))
		if !ok {
			continue
		}
		analysis.recordImportedInterfaceImplByName(typeName, embeddedName, embeddedIface)
		analysis.recordImportedEmbeddedInterfaceImpls(typeName, embeddedIface)
	}
}

func (analysis *transpileFileAnalysis) recordImportedEmbeddedInterfaceImplsForConcrete(typeName string, concrete types.Type, ifaceType *types.Interface) {
	if concrete == nil || ifaceType == nil {
		return
	}
	for i := 0; i < ifaceType.NumEmbeddeds(); i++ {
		embeddedName, embeddedIface, ok := importedTranspiledInterfaceFromType(ifaceType.EmbeddedType(i))
		if !ok {
			continue
		}
		embeddedIface.Complete()
		if types.Implements(concrete, embeddedIface) {
			analysis.recordImportedInterfaceImplByName(typeName, embeddedName, embeddedIface)
		}
		analysis.recordImportedEmbeddedInterfaceImplsForConcrete(typeName, concrete, embeddedIface)
	}
}

func (analysis *transpileFileAnalysis) recordImportedPointerInterfaceImplByName(typeName, ifaceName string, ifaceType *types.Interface) {
	if typeName == "" || ifaceName == "" || ifaceType == nil {
		return
	}
	if analysis.importedPointerInterfaceImpls[typeName] == nil {
		analysis.importedPointerInterfaceImpls[typeName] = make(map[string]*types.Interface)
	}
	analysis.importedPointerInterfaceImpls[typeName][ifaceName] = ifaceType
}

func (analysis *transpileFileAnalysis) recordImportedPointerEmbeddedInterfaceImpls(typeName string, ifaceType *types.Interface) {
	if ifaceType == nil {
		return
	}
	for i := 0; i < ifaceType.NumEmbeddeds(); i++ {
		embeddedName, embeddedIface, ok := importedTranspiledInterfaceFromType(ifaceType.EmbeddedType(i))
		if !ok {
			continue
		}
		analysis.recordImportedPointerInterfaceImplByName(typeName, embeddedName, embeddedIface)
		analysis.recordImportedPointerEmbeddedInterfaceImpls(typeName, embeddedIface)
	}
}

func (analysis *transpileFileAnalysis) recordImportedOrderedConstraintImpls(typeInfo *TypeInfo) {
	if typeInfo == nil || typeInfo.pkg == nil || typeInfo.pkg.Scope() == nil {
		return
	}
	orderedIfaces := importedOrderedConstraintInterfaces(typeInfo)
	if len(orderedIfaces) == 0 {
		return
	}
	scope := typeInfo.pkg.Scope()
	for _, name := range scope.Names() {
		typeName, ok := scope.Lookup(name).(*types.TypeName)
		if !ok {
			continue
		}
		named, ok := types.Unalias(typeName.Type()).(*types.Named)
		if !ok || named.Obj() == nil || named.Obj().Pkg() != typeInfo.pkg {
			continue
		}
		if _, isInterface := types.Unalias(named.Underlying()).(*types.Interface); isInterface {
			continue
		}
		for ifaceName, ifaceType := range orderedIfaces {
			if !types.Satisfies(named, ifaceType) {
				continue
			}
			if analysis.importedInterfaceImpls[name] == nil {
				analysis.importedInterfaceImpls[name] = make(map[string]*types.Interface)
			}
			analysis.importedInterfaceImpls[name][ifaceName] = ifaceType
		}
	}
}

func importedOrderedConstraintInterfaces(typeInfo *TypeInfo) map[string]*types.Interface {
	if typeInfo == nil || typeInfo.pkg == nil {
		return nil
	}
	interfaces := make(map[string]*types.Interface)
	for _, pkg := range typeInfo.pkg.Imports() {
		if pkg == nil || pkg.Scope() == nil || isStubBackedStdlibPackagePath(pkg.Path()) {
			continue
		}
		for _, name := range pkg.Scope().Names() {
			typeName, ok := pkg.Scope().Lookup(name).(*types.TypeName)
			if !ok {
				continue
			}
			named, ok := types.Unalias(typeName.Type()).(*types.Named)
			if !ok || named.Obj() == nil {
				continue
			}
			iface, ok := named.Underlying().(*types.Interface)
			if !ok || !interfaceEmbedsOnlyOrderedTerms(iface) {
				continue
			}
			// A constraint the program never reaches is not written, so
			// there is no trait to implement (as in
			// importedTranspiledInterfaceFromType).
			if sourceMappedDeclIsPruned(named.Obj()) {
				continue
			}
			iface.Complete()
			interfaces[goTypesNamedTypeToRust(named)] = iface
		}
	}
	return interfaces
}

func (analysis *transpileFileAnalysis) recordExternalLocalInterfaceArg(expected, argType types.Type) {
	if expected == nil || argType == nil {
		return
	}
	ifaceName, ok := localNamedInterfaceTypeNameFromTypes(expected)
	if !ok {
		return
	}
	named, ok := types.Unalias(expected).(*types.Named)
	if !ok {
		return
	}
	ifaceType, ok := named.Underlying().(*types.Interface)
	if !ok {
		return
	}
	ifaceType.Complete()
	analysis.externalLocalInterfaceArgs = append(analysis.externalLocalInterfaceArgs, externalLocalInterfaceArg{
		ifaceName: ifaceName,
		ifaceType: ifaceType,
		argType:   argType,
	})
}

func (analysis *transpileFileAnalysis) externalLocalInterfaceImpls(interfaces map[string]*ast.InterfaceType) map[string]map[string]externalLocalInterfaceImpl {
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.pkg == nil {
		return nil
	}
	impls := make(map[string]map[string]externalLocalInterfaceImpl)
	var record func(ifaceName string, ifaceType *types.Interface, concrete types.Type)
	record = func(ifaceName string, ifaceType *types.Interface, concrete types.Type) {
		if ifaceName == "" || ifaceType == nil || concrete == nil {
			return
		}
		if _, ok := interfaces[ifaceName]; !ok {
			return
		}
		if !types.Implements(concrete, ifaceType) {
			return
		}
		// The trait of an interface embedding others of this package has
		// theirs as supertraits, which the type implements too.
		for i := 0; i < ifaceType.NumEmbeddeds(); i++ {
			embedded, ok := types.Unalias(ifaceType.EmbeddedType(i)).(*types.Named)
			if !ok || embedded.Obj() == nil || embedded.Obj().Pkg() != typeInfo.pkg {
				continue
			}
			if embeddedIface, ok := embedded.Underlying().(*types.Interface); ok {
				embeddedIface.Complete()
				record(embedded.Obj().Name(), embeddedIface, concrete)
			}
		}
		concreteType := concrete
		sourcePointerWrapper := false
		if ptr, ok := concreteType.(*types.Pointer); ok {
			concreteType = ptr.Elem()
			sourcePointerWrapper = true
		}
		named, ok := types.Unalias(concreteType).(*types.Named)
		if !ok || named.Obj() == nil || named.Obj().Pkg() == nil || named.Obj().Pkg() == typeInfo.pkg {
			return
		}
		rustType := goTypesNamedTypeToRust(named)
		_, sourceIsInterface := types.Unalias(named.Underlying()).(*types.Interface)
		implRustType := rustType
		if sourceIsInterface && !isStubBackedStdlibPackagePath(named.Obj().Pkg().Path()) {
			implRustType = rustLocalInterfaceTraitObject(rustType)
			sourcePointerWrapper = false
		} else if sourcePointerWrapper && sourceMappedPointerWrapperAvailable(named) {
			implRustType = sourceMappedPointerWrapperTypeName(named)
		} else {
			sourcePointerWrapper = false
		}
		if impls[ifaceName] == nil {
			impls[ifaceName] = make(map[string]externalLocalInterfaceImpl)
		}
		impls[ifaceName][implRustType] = externalLocalInterfaceImpl{
			ifaceAST:              interfaces[ifaceName],
			ifaceType:             ifaceType,
			sourceIsInterface:     sourceIsInterface,
			sourcePointerWrapper:  sourcePointerWrapper,
			sourcePointeeRustType: rustType,
			sourcePkgPath:         named.Obj().Pkg().Path(),
			sourceTypeName:        named.Obj().Name(),
		}
	}

	for _, arg := range analysis.externalLocalInterfaceArgs {
		record(arg.ifaceName, arg.ifaceType, arg.argType)
	}
	for _, node := range analysis.typeAssertExprs {
		ifaceName, ifaceType, _, candidates, ok := localInterfaceAssertionTarget(node)
		if !ok {
			continue
		}
		for _, candidate := range candidates {
			if candidate.external {
				record(ifaceName, ifaceType, candidate.typ)
			}
		}
	}
	for _, node := range analysis.typeSwitchStmts {
		analysis.recordExternalLocalInterfaceTypeSwitchImpls(node, record)
	}
	// Another package converts a type of a package this one imports to one
	// of this package's interfaces (crossPackageImplsByInterfacePackage).
	for _, conversion := range crossPackageImplsByInterfacePackage[typeInfo.pkg.Path()] {
		ifaceType, ok := conversion.iface.Underlying().(*types.Interface)
		if !ok {
			continue
		}
		ifaceType.Complete()
		record(conversion.iface.Obj().Name(), ifaceType, conversion.concrete)
	}
	// errors.As(err, &t) with t of one of the program's interfaces tries
	// the same candidates as err.(T) (writeErrorsAsInterfaceTarget), such
	// as *strconv.NumError for interface{ error; Unwrap() error }: each
	// needs the impl of the interface's trait.
	for _, call := range analysis.callExprs {
		ifaceName, ifaceType, ok := errorsAsLocalInterfaceTarget(call)
		if !ok {
			continue
		}
		for _, candidate := range localInterfaceAssertionCandidates(ifaceType, types.Universe.Lookup("error").Type()) {
			if candidate.external {
				record(ifaceName, ifaceType, candidate.typ)
			}
		}
	}
	return impls
}

func (analysis *transpileFileAnalysis) recordExternalLocalInterfaceTypeSwitchImpls(node *ast.TypeSwitchStmt, record func(string, *types.Interface, types.Type)) {
	if node.Assign == nil {
		return
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		return
	}
	var expr ast.Expr
	switch assign := node.Assign.(type) {
	case *ast.ExprStmt:
		if typeAssert, ok := assign.X.(*ast.TypeAssertExpr); ok {
			expr = typeAssert.X
		}
	case *ast.AssignStmt:
		if len(assign.Rhs) == 1 {
			if typeAssert, ok := assign.Rhs[0].(*ast.TypeAssertExpr); ok {
				expr = typeAssert.X
			}
		}
	}
	if expr == nil {
		return
	}
	subjectType := typeInfo.GetType(expr)
	// A case of a local interface type tries the external types that
	// implement it, such as time.Duration for case stringer in a switch on
	// an any value: each needs the impl of the case's trait.
	for _, clauseNode := range node.Body.List {
		clause := clauseNode.(*ast.CaseClause)
		for _, caseExpr := range clause.List {
			caseType := typeInfo.GetType(caseExpr)
			caseIfaceName, ok := localNamedInterfaceTypeNameFromTypes(caseType)
			if !ok {
				continue
			}
			caseNamed, ok := types.Unalias(caseType).(*types.Named)
			if !ok {
				continue
			}
			caseIface, ok := caseNamed.Underlying().(*types.Interface)
			if !ok {
				continue
			}
			caseIface.Complete()
			for _, candidate := range localInterfaceAssertionCandidates(caseIface, subjectType) {
				if candidate.external {
					record(caseIfaceName, caseIface, candidate.typ)
				}
			}
		}
	}
	ifaceName, ok := localNamedInterfaceTypeNameFromTypes(subjectType)
	if !ok {
		return
	}
	named, ok := types.Unalias(subjectType).(*types.Named)
	if !ok {
		return
	}
	ifaceType, ok := named.Underlying().(*types.Interface)
	if !ok {
		return
	}
	ifaceType.Complete()
	for _, clauseNode := range node.Body.List {
		clause := clauseNode.(*ast.CaseClause)
		for _, caseExpr := range clause.List {
			if ident, ok := caseExpr.(*ast.Ident); ok && ident.Name == "nil" {
				continue
			}
			record(ifaceName, ifaceType, typeInfo.GetType(caseExpr))
		}
	}
}

// embeddedFields tracks which fields come from embedded structs
// map[structType][fieldName] -> embeddedTypeName
var embeddedFields = make(map[string]map[string]string)

// FieldAccessInfo describes how to access a field, including through embedded structs
type FieldAccessInfo struct {
	Found        bool     // True if the field was actually found in the struct or its embeds
	IsPromoted   bool     // True if field comes from embedded struct
	EmbeddedPath []string // Path of embedded types to traverse (e.g., ["B", "A"] for C.B.A)
	FieldName    string   // The actual field name (snake_case)
}

func fieldAccessInfoFromSelection(sel *ast.SelectorExpr, typeInfo *TypeInfo) (FieldAccessInfo, bool) {
	if sel == nil || typeInfo == nil || typeInfo.info == nil {
		return FieldAccessInfo{}, false
	}
	selection, ok := typeInfo.info.Selections[sel]
	if !ok {
		return fieldAccessInfoFromLookup(sel, typeInfo)
	}
	if selection.Kind() != types.FieldVal {
		return FieldAccessInfo{}, false
	}
	return fieldAccessInfoFromTypeIndex(selection.Recv(), selection.Index())
}

func fieldAccessInfoFromLookup(sel *ast.SelectorExpr, typeInfo *TypeInfo) (FieldAccessInfo, bool) {
	if sel == nil || typeInfo == nil || sel.X == nil {
		return FieldAccessInfo{}, false
	}
	recv := typeInfo.GetType(sel.X)
	if recv == nil {
		return FieldAccessInfo{}, false
	}
	obj, index, _ := types.LookupFieldOrMethod(recv, true, typeInfo.pkg, sel.Sel.Name)
	field, ok := obj.(*types.Var)
	if !ok || field == nil || !field.IsField() {
		return FieldAccessInfo{}, false
	}
	return fieldAccessInfoFromTypeIndex(recv, index)
}

func fieldAccessInfoFromTypeIndex(recv types.Type, index []int) (FieldAccessInfo, bool) {
	if len(index) == 0 {
		return FieldAccessInfo{}, false
	}

	embeddedPath := make([]string, 0, len(index)-1)
	currentType := recv
	for i, fieldIndex := range index {
		structType, ok := structUnderlyingThroughPointers(currentType)
		if !ok || fieldIndex < 0 || fieldIndex >= structType.NumFields() {
			return FieldAccessInfo{}, false
		}
		field := structType.Field(fieldIndex)
		if i == len(index)-1 {
			return FieldAccessInfo{
				Found:        true,
				IsPromoted:   len(embeddedPath) > 0,
				EmbeddedPath: embeddedPath,
				FieldName:    ToSnakeCase(field.Name()),
			}, true
		}
		embeddedPath = append(embeddedPath, field.Name())
		currentType = field.Type()
	}
	return FieldAccessInfo{}, false
}

func structUnderlyingThroughPointers(typ types.Type) (*types.Struct, bool) {
	for typ != nil {
		typ = types.Unalias(typ)
		if ptr, ok := typ.(*types.Pointer); ok {
			typ = ptr.Elem()
			continue
		}
		underlying := types.Unalias(typ.Underlying())
		if ptr, ok := underlying.(*types.Pointer); ok {
			typ = ptr.Elem()
			continue
		}
		structType, ok := underlying.(*types.Struct)
		return structType, ok
	}
	return nil, false
}

func collectComparableStructTypes(file *ast.File) map[string]bool {
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		return make(map[string]bool)
	}
	return analyzeTranspileFile(file, typeInfo).comparableStructTypes
}

func collectMapKeyStructTypesFromFiles(files []*ast.File, typeInfo *TypeInfo) map[string]bool {
	return analyzeTranspileFiles(files, typeInfo).mapKeyStructTypes
}

func mapKeyTypeFromMapType(typeInfo *TypeInfo, mapType *ast.MapType) types.Type {
	if typeInfo == nil || mapType == nil {
		return nil
	}
	if typ := typeInfo.GetType(mapType); typ != nil {
		if typedMap, ok := types.Unalias(typ).Underlying().(*types.Map); ok {
			return typedMap.Key()
		}
	}
	return typeInfo.GetType(mapType.Key)
}

// withAssignableLocalInterfaces adds to the local interfaces compared with
// == and != each local interface whose values can be put in one of them. A
// comparison of the wider one compares such a value through its own
// interface's equality, by an adapter or a supertrait, so that equality
// must panic for an uncomparable dynamic type too.
func withAssignableLocalInterfaces(compared map[string]bool) map[string]bool {
	typeInfo := GetTypeInfo()
	if len(compared) == 0 || typeInfo == nil || typeInfo.pkg == nil || typeInfo.pkg.Scope() == nil {
		return compared
	}
	scope := typeInfo.pkg.Scope()
	widened := make(map[string]bool, len(compared))
	for name := range compared {
		widened[name] = true
	}
	for _, name := range scope.Names() {
		if widened[name] {
			continue
		}
		source, _ := localInterfaceNamedTypeByName(name)
		if source == nil {
			continue
		}
		for target := range compared {
			targetNamed, _ := localInterfaceNamedTypeByName(target)
			if targetNamed != nil && types.AssignableTo(source, targetNamed) {
				widened[name] = true
				break
			}
		}
	}
	return widened
}

func collectLocalInterfaceEqualityTypes(file *ast.File) map[string]bool {
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.info == nil {
		return make(map[string]bool)
	}
	return analyzeTranspileFile(file, typeInfo).localInterfaceEqualityTypes
}

func isSlicesContainsCall(call *ast.CallExpr) bool {
	sel, ok := call.Fun.(*ast.SelectorExpr)
	if !ok || sel.Sel.Name != "Contains" {
		return false
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.info == nil {
		return false
	}
	ident, ok := sel.X.(*ast.Ident)
	if !ok {
		return false
	}
	pkgName, ok := typeInfo.info.Uses[ident].(*types.PkgName)
	return ok && pkgName.Imported() != nil && pkgName.Imported().Path() == "slices"
}

func localInterfaceSliceElemName(typ types.Type) (string, bool) {
	switch t := types.Unalias(typ).(type) {
	case *types.Slice:
		return localNamedInterfaceTypeNameFromTypes(t.Elem())
	case *types.Array:
		return localNamedInterfaceTypeNameFromTypes(t.Elem())
	default:
		return "", false
	}
}

// comparedAnonymousStructs holds the anonymous struct types that the file
// being written compares with == or !=.
var comparedAnonymousStructs []*types.Struct

// markComparedAnonymousStruct records an anonymous struct type that is
// compared, and marks the structs of this package that its fields hold.
func (analysis *transpileFileAnalysis) markComparedAnonymousStruct(typ types.Type, typeInfo *TypeInfo) {
	analysis.markComparedAnonymousStructOnce(typ, typeInfo, map[*types.Struct]bool{})
}

// markComparedAnonymousStructOnce is markComparedAnonymousStruct for one
// walk: visited holds the unnamed struct types already marked, so a type
// reached along several paths, as through aliases, is walked once.
func (analysis *transpileFileAnalysis) markComparedAnonymousStructOnce(typ types.Type, typeInfo *TypeInfo, visited map[*types.Struct]bool) {
	if typ == nil || typeInfo == nil {
		return
	}
	structType, ok := types.Unalias(typ).(*types.Struct)
	if !ok || visited[structType] {
		return
	}
	visited[structType] = true
	analysis.comparedAnonymousStructs = append(analysis.comparedAnonymousStructs, structType)
	for i := 0; i < structType.NumFields(); i++ {
		// An array field compares its elements.
		fieldType := keyFieldElementType(structType.Field(i).Type())
		// An unnamed struct field, as in struct{ p struct{ x int } }, is
		// compared with the struct it is in.
		if _, nested := fieldType.(*types.Struct); nested {
			analysis.markComparedAnonymousStructOnce(fieldType, typeInfo, visited)
			continue
		}
		named, ok := fieldType.(*types.Named)
		if !ok {
			continue
		}
		if _, isStruct := named.Underlying().(*types.Struct); isStruct && named.Obj().Pkg() == typeInfo.pkg {
			markComparableStructWithFields(analysis.comparableStructTypes, named, typeInfo.pkg)
		}
	}
}

// anonymousStructAliasIsCompared reports whether a type declared inside a
// function, which is written as the anonymous struct typeName, is compared.
func anonymousStructAliasIsCompared(typeName string) bool {
	for alias, target := range anonymousStructAliases {
		if target == typeName && comparableStructTypes[alias] {
			return true
		}
	}
	return false
}

// anonymousStructIsCompared reports whether the anonymous struct written as
// structType is one that the file compares.
// anonymousStructIsPackageMapKey reports whether the anonymous struct
// written as structType keys a map anywhere in the package: a file that
// writes it, such as one returning struct{ x, y int }, gives it the equality
// and order a key needs even when the map is in another file.
func anonymousStructIsPackageMapKey(structType *ast.StructType) bool {
	typeInfo := GetTypeInfo()
	if typeInfo == nil || structType == nil {
		return false
	}
	st, ok := types.Unalias(typeInfo.GetType(structType)).(*types.Struct)
	return ok && currentMapKeyStructTypes()[mapKeyStructFieldsKey(st)]
}

func anonymousStructIsCompared(structType *ast.StructType) bool {
	if len(comparedAnonymousStructs) == 0 {
		return false
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		return false
	}
	typ := typeInfo.GetType(structType)
	if typ == nil {
		return false
	}
	for _, compared := range comparedAnonymousStructs {
		if types.Identical(typ, compared) {
			return true
		}
	}
	return false
}

// comparesInterfaceValues reports whether comparing x with y compares two
// interface values' dynamic values: an operand is an interface, error
// aside, and neither is nil. A struct the package boxes then needs its Go
// equality for go_any_values_eq to compare it with (#423).
func comparesInterfaceValues(info *types.Info, x, y ast.Expr) bool {
	operands := []ast.Expr{x, y}
	for _, operand := range operands {
		if tv, ok := info.Types[operand]; !ok || tv.IsNil() {
			return false
		}
	}
	for _, operand := range operands {
		t := info.Types[operand].Type
		if t == nil {
			continue
		}
		if _, isTypeParam := types.Unalias(t).(*types.TypeParam); isTypeParam {
			continue
		}
		if types.IsInterface(t) && !isErrorInterfaceType(t) {
			return true
		}
	}
	return false
}

// switchComparesInterfaceValues reports whether a case of the expression
// switch sw compares its tag as comparesInterfaceValues does.
func switchComparesInterfaceValues(info *types.Info, sw *ast.SwitchStmt) bool {
	for _, stmt := range sw.Body.List {
		clause, ok := stmt.(*ast.CaseClause)
		if !ok {
			continue
		}
		for _, value := range clause.List {
			if comparesInterfaceValues(info, sw.Tag, value) {
				return true
			}
		}
	}
	return false
}

// markBoxableComparableStructs marks every comparable struct declared at the
// package level of pkg, with the structs its fields hold, as compared: any of
// them can be the dynamic value of the interfaces a package compares.
func markBoxableComparableStructs(result map[string]bool, pkg *types.Package) {
	if pkg == nil || result == nil {
		return
	}
	scope := pkg.Scope()
	for _, name := range scope.Names() {
		typeName, ok := scope.Lookup(name).(*types.TypeName)
		if !ok || typeName.IsAlias() {
			continue
		}
		named, ok := typeName.Type().(*types.Named)
		if !ok || named.TypeParams().Len() > 0 {
			continue
		}
		if _, isStruct := named.Underlying().(*types.Struct); isStruct && types.Comparable(named) {
			markComparableStructWithFields(result, named, pkg)
		}
	}
}

// markBoxableLocalComparableStructs marks each comparable struct type
// declared in a function of the package as compared. Such a type is written
// as the anonymous struct of its fields, which markBoxableComparableStructs
// does not reach, and a value of it can be what the compared interfaces
// hold (#521).
func (analysis *transpileFileAnalysis) markBoxableLocalComparableStructs(typeInfo *TypeInfo) {
	if typeInfo == nil || typeInfo.pkg == nil || typeInfo.info == nil {
		return
	}
	var locals []*types.Named
	for _, def := range typeInfo.info.Defs {
		typeName, ok := def.(*types.TypeName)
		if !ok || typeName.IsAlias() || typeName.Pkg() != typeInfo.pkg || typeName.Parent() == typeInfo.pkg.Scope() {
			continue
		}
		named, ok := typeName.Type().(*types.Named)
		if !ok || named.TypeParams().Len() > 0 {
			continue
		}
		if _, isStruct := named.Underlying().(*types.Struct); isStruct && types.Comparable(named) {
			locals = append(locals, named)
		}
	}
	for _, named := range locals {
		st := named.Underlying().(*types.Struct)
		if localStructShapeIsShared(named, st, locals, typeInfo) {
			// Another type is written as the same anonymous struct, so a
			// value of either would compare equal to a value of the
			// other; Go compares them as unequal types. They stay
			// without equality, and comparing them panics as it did.
			continue
		}
		analysis.markComparedAnonymousStruct(st, typeInfo)
	}
}

// localStructShapeIsShared reports whether a type other than named, local
// to a function too or an unnamed struct a value has, has the fields of st:
// it is written as the same anonymous struct, which cannot tell the two
// types apart.
func localStructShapeIsShared(named *types.Named, st *types.Struct, locals []*types.Named, typeInfo *TypeInfo) bool {
	for _, other := range locals {
		if other != named && types.Identical(other.Underlying(), st) {
			return true
		}
	}
	for _, tv := range typeInfo.info.Types {
		if tv.IsType() || tv.Type == nil {
			continue
		}
		if unnamed, ok := types.Unalias(tv.Type).(*types.Struct); ok && types.Identical(unnamed, st) {
			return true
		}
	}
	return false
}

// markBoxableMapKeyStructs marks each comparable struct type of the package
// as a map key, as markMapKeyStructType marks one: a value of any of them
// can be a key of a map[any]V. That takes in the struct types declared in
// functions, which are written as the anonymous struct of their fields.
func markBoxableMapKeyStructs(result map[string]bool, typeInfo *TypeInfo) {
	if result == nil || typeInfo == nil || typeInfo.pkg == nil || typeInfo.info == nil {
		return
	}
	for _, def := range typeInfo.info.Defs {
		typeName, ok := def.(*types.TypeName)
		if !ok || typeName.IsAlias() || typeName.Pkg() != typeInfo.pkg {
			continue
		}
		named, ok := typeName.Type().(*types.Named)
		if !ok || named.TypeParams().Len() > 0 {
			continue
		}
		if _, isStruct := named.Underlying().(*types.Struct); isStruct && types.Comparable(named) {
			markMapKeyStructType(result, named, typeInfo)
		}
	}
	// An unnamed struct, struct{ X int }{1}, is written as the anonymous
	// struct of its fields, which needs the order too.
	for _, tv := range typeInfo.info.Types {
		if st, ok := types.Unalias(tv.Type).(*types.Struct); ok && types.Comparable(st) && !typeMentionsTypeParam(st) {
			markMapKeyStructType(result, st, typeInfo)
		}
	}
}

func markComparableStructType(result map[string]bool, typ types.Type) {
	if typ == nil {
		return
	}
	if st, ok := types.Unalias(typ).(*types.Struct); ok {
		markComparablePackageStructAlias(result, st)
		return
	}
	named, ok := types.Unalias(typ).(*types.Named)
	if !ok {
		return
	}
	if _, ok := named.Underlying().(*types.Struct); ok {
		result[named.Obj().Name()] = true
		// Rust equality on the struct needs equality on the structs its
		// fields hold, as Go's does.
		if typeInfo := GetTypeInfo(); typeInfo != nil && typeInfo.pkg != nil && named.Obj().Pkg() == typeInfo.pkg {
			markComparableStructWithFields(result, named, typeInfo.pkg)
		}
	}
}

// markComparablePackageStructAlias marks the struct written for a
// package-level alias of the unnamed struct type st, type Polar = struct{
// R, Theta float64 }, as compared, with the structs of the package that its
// fields hold.
func markComparablePackageStructAlias(result map[string]bool, st *types.Struct) {
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.pkg == nil {
		return
	}
	name := packageStructAliasGoName(typeInfo.pkg, st)
	if name == "" {
		return
	}
	for i := 0; i < st.NumFields(); i++ {
		fieldType := types.Unalias(st.Field(i).Type())
		for {
			array, ok := fieldType.(*types.Array)
			if !ok {
				break
			}
			fieldType = types.Unalias(array.Elem())
		}
		named, ok := fieldType.(*types.Named)
		if !ok {
			continue
		}
		if _, isStruct := named.Underlying().(*types.Struct); !isStruct {
			continue
		}
		if named.Obj() == nil || named.Obj().Pkg() != typeInfo.pkg {
			// Another package's struct has no equality this package can
			// give it.
			return
		}
		markComparableStructWithFields(result, named, typeInfo.pkg)
	}
	result[name] = true
}

// markComparableStructWithFields marks a struct of the current package as
// compared, together with the structs of the current package that its fields
// hold: Rust equality on the struct needs equality on each of them. It marks
// nothing when a field holds a struct of another package, whose Rust type
// this package cannot give equality.
func markComparableStructWithFields(result map[string]bool, named *types.Named, pkg *types.Package) {
	var structs []string
	seen := map[*types.Named]bool{}
	var collect func(typ types.Type) bool
	collect = func(typ types.Type) bool {
		switch t := types.Unalias(typ).(type) {
		case *types.Array:
			return collect(t.Elem())
		case *types.Named:
			st, ok := t.Underlying().(*types.Struct)
			if !ok {
				if array, ok := t.Underlying().(*types.Array); ok {
					return collect(array.Elem())
				}
				return true
			}
			if t.Obj() == nil || t.Obj().Pkg() != pkg || t.TypeArgs().Len() > 0 {
				return false
			}
			if seen[t] {
				return true
			}
			seen[t] = true
			structs = append(structs, t.Obj().Name())
			for i := 0; i < st.NumFields(); i++ {
				if !collect(st.Field(i).Type()) {
					return false
				}
			}
			return true
		case *types.Struct:
			for i := 0; i < t.NumFields(); i++ {
				if !collect(t.Field(i).Type()) {
					return false
				}
			}
			return true
		}
		return true
	}
	if !collect(named) {
		return
	}
	for _, name := range structs {
		result[name] = true
	}
}

func markMapKeyStructType(result map[string]bool, typ types.Type, typeInfo *TypeInfo) {
	markMapKeyStructTypeOnce(result, typ, typeInfo, map[types.Type]bool{})
}

// markMapKeyStructTypeOnce is markMapKeyStructType for one walk of a key's
// types: visited holds the struct types already marked, by identity, so a
// type reached along several paths is walked once, and a function-local type
// that shares a package-level type's name is still walked.
func markMapKeyStructTypeOnce(result map[string]bool, typ types.Type, typeInfo *TypeInfo, visited map[types.Type]bool) {
	if typ == nil {
		return
	}
	// A defined array key, map[Grid]string, is its newtype, which needs
	// the equality and order a key does, as a defined array field of a key
	// does (#344).
	markMapKeyDefinedArrayTypes(result, typ, typeInfo)
	// An array key, map[[2]K]string, orders by its elements, so a struct
	// element needs the Ord a key does (#363).
	typ = keyFieldElementType(typ)
	// An unnamed struct type, as in map[struct{ x, y int }]bool, is written
	// as the anonymous struct of its fields (#326).
	if st, ok := types.Unalias(typ).(*types.Struct); ok {
		if visited[st] {
			return
		}
		visited[st] = true
		result[mapKeyStructFieldsKey(st)] = true
		// A package-level alias of the type is written as a struct of its
		// own name.
		if typeInfo != nil {
			if name := packageStructAliasGoName(typeInfo.pkg, st); name != "" {
				result[name] = true
			}
		}
		markNestedMapKeyStructFields(result, st, typeInfo, visited)
		return
	}
	named, ok := types.Unalias(typ).(*types.Named)
	if !ok || named.Obj() == nil {
		return
	}
	if typeInfo != nil && typeInfo.pkg != nil && named.Obj().Pkg() != typeInfo.pkg {
		return
	}
	if st, ok := named.Underlying().(*types.Struct); ok {
		if visited[named] {
			return
		}
		visited[named] = true
		result[named.Obj().Name()] = true
		// A struct type declared in a function is written as the anonymous
		// struct of its fields (#325): record those fields too, which
		// structNeedsOrd looks the anonymous struct up by.
		if pkg := named.Obj().Pkg(); pkg != nil && named.Obj().Parent() != pkg.Scope() {
			result[mapKeyStructFieldsKey(st)] = true
		}
		markNestedMapKeyStructFields(result, st, typeInfo, visited)
	}
}

// markNestedMapKeyStructFields marks the struct fields of the map key struct
// st, an unnamed one as p in map[struct{ p struct{ x int } }]bool or one of
// the package's named structs as P in map[struct{ P Point }]bool, through
// array fields too: the key's Ord needs Ord on each of them.
func markNestedMapKeyStructFields(result map[string]bool, st *types.Struct, typeInfo *TypeInfo, visited map[types.Type]bool) {
	for i := 0; i < st.NumFields(); i++ {
		// A blank field is left out of the key's comparisons (#415).
		if st.Field(i).Name() == "_" {
			continue
		}
		markMapKeyDefinedArrayTypes(result, st.Field(i).Type(), typeInfo)
		fieldType := keyFieldElementType(st.Field(i).Type())
		switch field := fieldType.(type) {
		case *types.Struct:
			markMapKeyStructTypeOnce(result, field, typeInfo, visited)
		case *types.Named:
			if _, isStruct := field.Underlying().(*types.Struct); isStruct {
				markMapKeyStructTypeOnce(result, field, typeInfo, visited)
			}
		}
	}
}

// markMapKeyDefinedArrayTypes marks the defined array types of this package
// that a key's field of type typ holds, type Pair [2]Point and any defined
// array inside it: the newtype needs the equality and order a key's field
// does (#344).
func markMapKeyDefinedArrayTypes(result map[string]bool, typ types.Type, typeInfo *TypeInfo) {
	for {
		typ = types.Unalias(typ)
		if array, ok := typ.(*types.Array); ok {
			typ = array.Elem()
			continue
		}
		named, ok := typ.(*types.Named)
		if !ok || named.Obj() == nil {
			return
		}
		array, ok := named.Underlying().(*types.Array)
		if !ok {
			return
		}
		if typeInfo == nil || typeInfo.pkg == nil || named.Obj().Pkg() == typeInfo.pkg {
			result[mapKeyDefinedArrayKey(named.Obj())] = true
		}
		// type KeyPair Pair holds a Pair in its cell, which then needs
		// the same equality and order.
		if declared, ok := types.Unalias(definedTypeDeclaredTypes[named.Obj()]).(*types.Named); ok {
			typ = declared
			continue
		}
		typ = array.Elem()
	}
}

// definedTypeDeclaredTypes are the types each defined type of the package
// being analyzed is declared as: Pair for type KeyPair Pair, which
// Underlying passes over to [2]Point.
var definedTypeDeclaredTypes = map[types.Object]types.Type{}

func collectDefinedTypeDeclaredTypes(files []*ast.File, typeInfo *TypeInfo) map[types.Object]types.Type {
	declared := map[types.Object]types.Type{}
	if typeInfo == nil || typeInfo.info == nil {
		return declared
	}
	for _, file := range files {
		ast.Inspect(file, func(n ast.Node) bool {
			spec, ok := n.(*ast.TypeSpec)
			if !ok || spec.Assign.IsValid() {
				return true
			}
			if obj := typeInfo.info.Defs[spec.Name]; obj != nil {
				if declaredType := typeInfo.GetType(spec.Type); declaredType != nil {
					declared[obj] = declaredType
				}
			}
			return true
		})
	}
	return declared
}

// mapKeyDefinedArrayKey is the entry markMapKeyDefinedArrayTypes makes for
// the defined array type obj declares. It names the declaration, not only
// the type's name, so a struct of the same name declared in a function,
// which a key marks by its name, does not mark the array too.
func mapKeyDefinedArrayKey(obj types.Object) string {
	return "defined array " + obj.Name() + " at " + strconv.Itoa(int(obj.Pos()))
}

// keyFieldElementType is the type a comparison of a field of type typ
// compares element by element: the element of an array, [2]Point or a
// defined array type, through every array layer, and typ itself otherwise.
func keyFieldElementType(typ types.Type) types.Type {
	for {
		typ = types.Unalias(typ)
		if array, ok := typ.(*types.Array); ok {
			typ = array.Elem()
			continue
		}
		if named, ok := typ.(*types.Named); ok {
			if array, ok := named.Underlying().(*types.Array); ok {
				typ = array.Elem()
				continue
			}
		}
		return typ
	}
}

// registerMapKeyAnonymousStructs names the unnamed struct types that key a
// map in file, as in map[struct{ x, y int }]bool, before the file is
// written: the map's type is written from go/types, which finds a struct
// type only once it has a name (#326). Type switch cases and type
// assertions, v.(struct{ A int }), are written from go/types the same way,
// and can come before any literal of the type names it.
func registerMapKeyAnonymousStructs(file *ast.File) {
	if file == nil {
		return
	}
	typeInfo := GetTypeInfo()
	nameTargetStruct := func(expr ast.Expr) {
		expr = unwrapParens(expr)
		if star, ok := expr.(*ast.StarExpr); ok {
			expr = unwrapParens(star.X)
		}
		st, ok := expr.(*ast.StructType)
		if !ok || typeInfo == nil {
			return
		}
		structType, ok := types.Unalias(typeInfo.GetType(st)).(*types.Struct)
		if !ok || packageStructAliasName(structType) != "" {
			return
		}
		generateAnonymousStructType(st)
	}
	visit := func(node ast.Node) bool {
		switch n := node.(type) {
		case *ast.TypeAssertExpr:
			if n.Type != nil {
				nameTargetStruct(n.Type)
			}
		case *ast.TypeSwitchStmt:
			for _, stmt := range n.Body.List {
				if clause, ok := stmt.(*ast.CaseClause); ok {
					for _, caseType := range clause.List {
						nameTargetStruct(caseType)
					}
				}
			}
		}
		if mapType, ok := node.(*ast.MapType); ok {
			// The struct elements of an array key, map[[2]struct{ a int }]T,
			// are named the same way (#363).
			key := unwrapParens(mapType.Key)
			for array, ok := key.(*ast.ArrayType); ok && array.Len != nil; array, ok = key.(*ast.ArrayType) {
				key = unwrapParens(array.Elt)
			}
			if st, ok := key.(*ast.StructType); ok {
				// Only a key go/types knows as a struct type is named.
				if typeInfo == nil {
					return true
				}
				keyType, ok := types.Unalias(typeInfo.GetType(st)).(*types.Struct)
				if !ok {
					return true
				}
				// A package-level alias of the same struct type, such as
				// type pos = struct{ x, y int }, already names it.
				if packageStructAliasName(keyType) != "" {
					return true
				}
				generateAnonymousStructType(st)
			}
		}
		return true
	}
	// A declaration the emission pass prunes writes no map, so its map keys
	// need no struct; one of them could name a type that is never written.
	for _, decl := range file.Decls {
		switch decl := decl.(type) {
		case *ast.FuncDecl:
			if !isPrunedSourceDecl(decl.Name) {
				ast.Inspect(decl, visit)
			}
		case *ast.GenDecl:
			for _, spec := range decl.Specs {
				if typeSpec, ok := spec.(*ast.TypeSpec); ok && isPrunedSourceDecl(typeSpec.Name) {
					continue
				}
				ast.Inspect(spec, visit)
			}
		default:
			ast.Inspect(decl, visit)
		}
	}
}

// packageStructAliasName is the Rust name of a package-level alias of the
// unnamed struct type st, such as pos for type pos = struct{ x, y int },
// which is written as a struct of that name, or "" when there is none.
func packageStructAliasName(st *types.Struct) string {
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		return ""
	}
	if name := packageStructAliasGoName(typeInfo.pkg, st); name != "" {
		return RustTypeNameForUse(name)
	}
	return ""
}

// packageStructAliasGoName is the Go name of a package-level alias in pkg of
// the unnamed struct type st, or "" when there is none.
func packageStructAliasGoName(pkg *types.Package, st *types.Struct) string {
	if pkg == nil || st == nil {
		return ""
	}
	scope := pkg.Scope()
	for _, name := range scope.Names() {
		typeName, ok := scope.Lookup(name).(*types.TypeName)
		if !ok || !typeName.IsAlias() {
			continue
		}
		// An alias the emitter prunes is never written, so its name cannot
		// stand for the struct.
		if sourceMappedDeclIsPruned(typeName) {
			continue
		}
		if aliased, ok := types.Unalias(typeName.Type()).(*types.Struct); ok && types.Identical(aliased, st) {
			return name
		}
	}
	return ""
}

// mapKeyStructFieldsKey is the key a struct of these fields, used as a map
// key, is recorded under in mapKeyStructTypes when it has no name of its
// own in the Rust it is written as.
func mapKeyStructFieldsKey(st *types.Struct) string {
	// Go's identity ignores alias names: struct{ X Count }, with
	// type Count = int, is struct{ X int }, so the key is the struct's
	// identity, not its spelling.
	return "struct-fields:" + strconv.Itoa(typeIdentityID(st))
}

var (
	// typeIdentityIDs holds the identity number of each type seen, by the
	// type itself; typeIdentitySignatures holds it by signature.
	typeIdentityIDs        = map[types.Type]int{}
	typeIdentitySignatures = map[string]int{}
)

// typeIdentityID numbers typ so that two types have the same number when
// Go's types.Identical holds for them. A type's signature names its parts
// by their numbers, so a type reached through many aliases, as
// type A2 = struct{ L, R A1 }, is numbered once and never spelled out.
func typeIdentityID(typ types.Type) int {
	if id, ok := typeIdentityIDs[typ]; ok {
		return id
	}
	var signature string
	switch t := typ.(type) {
	case *types.Alias:
		id := typeIdentityID(types.Unalias(t))
		typeIdentityIDs[typ] = id
		return id
	case *types.Basic:
		signature = fmt.Sprintf("basic %d", t.Kind())
	case *types.Named:
		// A defined type is its own; an instance is its origin's with its
		// type arguments.
		var b strings.Builder
		fmt.Fprintf(&b, "named %p", t.Origin())
		for i := 0; i < t.TypeArgs().Len(); i++ {
			fmt.Fprintf(&b, " %d", typeIdentityID(t.TypeArgs().At(i)))
		}
		signature = b.String()
	case *types.Struct:
		var b strings.Builder
		b.WriteString("struct")
		for i := 0; i < t.NumFields(); i++ {
			field := t.Field(i)
			name := field.Name()
			// An unexported field name is its package's.
			if !field.Exported() && field.Pkg() != nil {
				name = field.Pkg().Path() + "." + name
			}
			fmt.Fprintf(&b, " %q %t %q %d", name, field.Embedded(), t.Tag(i), typeIdentityID(field.Type()))
		}
		signature = b.String()
	case *types.Array:
		signature = fmt.Sprintf("array %d %d", t.Len(), typeIdentityID(t.Elem()))
	case *types.Slice:
		signature = fmt.Sprintf("slice %d", typeIdentityID(t.Elem()))
	case *types.Pointer:
		signature = fmt.Sprintf("pointer %d", typeIdentityID(t.Elem()))
	case *types.Map:
		signature = fmt.Sprintf("map %d %d", typeIdentityID(t.Key()), typeIdentityID(t.Elem()))
	case *types.Chan:
		signature = fmt.Sprintf("chan %d %d", t.Dir(), typeIdentityID(t.Elem()))
	default:
		signature = "type " + types.TypeString(typ, nil)
	}
	id, ok := typeIdentitySignatures[signature]
	if !ok {
		id = len(typeIdentitySignatures) + 1
		typeIdentitySignatures[signature] = id
	}
	typeIdentityIDs[typ] = id
	return id
}

func markComparableInterfaceImplementorStructs(typeDecls []struct {
	spec *ast.TypeSpec
	decl *ast.GenDecl
}, methods map[string][]*ast.FuncDecl, interfaces map[string]*ast.InterfaceType) {
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.info == nil {
		return
	}
	for _, decl := range typeDecls {
		structType, isStruct := decl.spec.Type.(*ast.StructType)
		if !isStruct || structHasTraitField(structType) {
			continue
		}
		obj, ok := typeInfo.info.Defs[decl.spec.Name].(*types.TypeName)
		if !ok || obj == nil || obj.Type() == nil || !types.Comparable(obj.Type()) {
			continue
		}
		for _, ifaceType := range interfaces {
			if implementsInterface(methods[decl.spec.Name.Name], ifaceType) {
				if named, ok := obj.Type().(*types.Named); ok {
					markComparableStructWithFields(comparableStructTypes, named, typeInfo.pkg)
				}
				break
			}
		}
	}
}

func typeSpecCompletenessScore(spec *ast.TypeSpec) int {
	if spec == nil {
		return 0
	}
	structType, ok := spec.Type.(*ast.StructType)
	if !ok || structType.Fields == nil {
		return 1
	}
	score := 1
	for _, field := range structType.Fields.List {
		if field == nil {
			continue
		}
		if field.Type != nil {
			score++
		}
	}
	return score
}

func importedTranspiledInterfaceFromType(typ types.Type) (string, *types.Interface, bool) {
	if typ == nil {
		return "", nil, false
	}
	named, ok := types.Unalias(typ).(*types.Named)
	if !ok || named.Obj() == nil || named.Obj().Pkg() == nil {
		return "", nil, false
	}
	intf, ok := named.Underlying().(*types.Interface)
	if !ok || intf.NumMethods() == 0 {
		return "", nil, false
	}
	typeInfo := GetTypeInfo()
	if typeInfo != nil && typeInfo.pkg != nil && named.Obj().Pkg() == typeInfo.pkg {
		return "", nil, false
	}
	// A bridged stdlib interface is handled by its hand-written stub, not a
	// transpiled trait. A source-transpiled stdlib package emits a real Rust
	// trait, so a current-package type implementing it still needs an impl.
	if isStubBackedStdlibPackagePath(named.Obj().Pkg().Path()) {
		return "", nil, false
	}
	if sourceMappedDeclIsPruned(named.Obj()) {
		return "", nil, false
	}
	return goTypesNamedTypeToRust(named), intf, true
}

func currentPackageConcreteTypeName(typ types.Type) (string, bool) {
	name, _, ok := currentPackageConcreteTypeNameForm(typ)
	return name, ok
}

func currentPackageConcreteTypeNameForm(typ types.Type) (name string, isPointer bool, ok bool) {
	named, isPointer, ok := currentPackageConcreteNamedTypeForm(typ)
	if !ok {
		return "", false, false
	}
	return named.Obj().Name(), isPointer, true
}

func currentPackageConcreteNamedTypeForm(typ types.Type) (named *types.Named, isPointer bool, ok bool) {
	if typ == nil {
		return nil, false, false
	}
	typ = types.Unalias(typ)
	if ptr, ok := typ.(*types.Pointer); ok {
		typ = types.Unalias(ptr.Elem())
		isPointer = true
	}
	named, ok = typ.(*types.Named)
	if !ok || named.Obj() == nil {
		return nil, false, false
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.pkg == nil || named.Obj().Pkg() != typeInfo.pkg {
		return nil, false, false
	}
	return named, isPointer, true
}

func collectImportedInterfaceImpls(file *ast.File) map[string]map[string]*types.Interface {
	if file == nil {
		return nil
	}
	return collectImportedInterfaceImplsFromFiles([]*ast.File{file})
}

func collectImportedInterfaceImplsFromFiles(files []*ast.File) map[string]map[string]*types.Interface {
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.info == nil {
		return nil
	}
	return analyzeTranspileFiles(files, typeInfo).importedInterfaceImpls
}

func importedInterfaceImplsForFile(file *ast.File) map[string]map[string]*types.Interface {
	if ctx := GetTranspileContext(); ctx != nil && ctx.Package != nil && len(ctx.Package.ImportedInterfaceImpls) > 0 {
		return ctx.Package.ImportedInterfaceImpls
	}
	return collectImportedInterfaceImpls(file)
}

type externalLocalInterfaceImpl struct {
	ifaceAST              *ast.InterfaceType
	ifaceType             *types.Interface
	sourceIsInterface     bool
	sourcePointerWrapper  bool
	sourcePointeeRustType string
	sourcePkgPath         string
	sourceTypeName        string
	// sourceIsStub marks a type of a bridged package, such as os.File,
	// whose stub methods return each non-error result in its own cell.
	sourceIsStub  bool
	sourceMethods map[string]*types.Signature
}

type externalLocalInterfaceArg struct {
	ifaceName string
	ifaceType *types.Interface
	argType   types.Type
}

type localInterfaceAssertionCandidate struct {
	rustType string
	external bool
	typ      types.Type
	// handleWrapper, for a candidate an interface{} holds as a pointer's
	// handle, is the pointer wrapper that implements the interface: a
	// match is wrapped in it.
	handleWrapper string
}

type anonymousInterfaceAssertionTrait struct {
	name       string
	iface      *types.Interface
	candidates []localInterfaceAssertionCandidate
}

var anonymousInterfaceAssertionTraits = make(map[string]anonymousInterfaceAssertionTrait)

func anonymousInterfaceAssertionTypeString(typ types.Type) string {
	return types.TypeString(typ, func(pkg *types.Package) string {
		if pkg == nil {
			return ""
		}
		return pkg.Path()
	})
}

func anonymousInterfaceAssertionKey(iface *types.Interface, candidates []localInterfaceAssertionCandidate) string {
	if iface == nil {
		return ""
	}
	iface.Complete()
	methods := make([]string, 0, iface.NumMethods())
	for i := 0; i < iface.NumMethods(); i++ {
		method := iface.Method(i)
		methods = append(methods, method.Name()+":"+anonymousInterfaceAssertionTypeString(method.Type()))
	}
	sort.Strings(methods)
	candidateTypes := make([]string, 0, len(candidates))
	for _, candidate := range candidates {
		candidateTypes = append(candidateTypes, candidate.rustType+":"+anonymousInterfaceAssertionTypeString(candidate.typ))
	}
	sort.Strings(candidateTypes)
	return strings.Join(methods, ";") + "|" + strings.Join(candidateTypes, ";")
}

func registerAnonymousInterfaceAssertionTrait(iface *types.Interface, candidates []localInterfaceAssertionCandidate) string {
	key := anonymousInterfaceAssertionKey(iface, candidates)
	if key == "" {
		return ""
	}
	if anonymousInterfaceAssertionTraits == nil {
		anonymousInterfaceAssertionTraits = make(map[string]anonymousInterfaceAssertionTrait)
	}
	if trait, ok := anonymousInterfaceAssertionTraits[key]; ok {
		return trait.name
	}
	name := fmt.Sprintf("GoAnonymousInterface%d", len(anonymousInterfaceAssertionTraits)+1)
	anonymousInterfaceAssertionTraits[key] = anonymousInterfaceAssertionTrait{
		name:       name,
		iface:      iface,
		candidates: append([]localInterfaceAssertionCandidate(nil), candidates...),
	}
	return name
}

func writeAnonymousInterfaceAssertionTraits(out *strings.Builder, first *bool) {
	if len(anonymousInterfaceAssertionTraits) == 0 {
		return
	}
	traits := make([]anonymousInterfaceAssertionTrait, 0, len(anonymousInterfaceAssertionTraits))
	for _, trait := range anonymousInterfaceAssertionTraits {
		traits = append(traits, trait)
	}
	slices.SortFunc(traits, func(a, b anonymousInterfaceAssertionTrait) int {
		return strings.Compare(a.name, b.name)
	})
	for _, trait := range traits {
		if !*first {
			out.WriteString("\n\n")
		}
		*first = false
		writeAnonymousInterfaceAssertionTrait(out, trait)
	}
}

func writeAnonymousInterfaceAssertionTrait(out *strings.Builder, trait anonymousInterfaceAssertionTrait) {
	if trait.name == "" || trait.iface == nil {
		return
	}
	TrackImport("Any")
	TrackImport("Display")
	trait.iface.Complete()
	traitSnake := traitMethodSuffix(trait.name)

	out.WriteString("pub trait ")
	out.WriteString(trait.name)
	out.WriteString(": std::fmt::Display + Any {\n")
	out.WriteString("    fn __go_clone_box_")
	out.WriteString(traitSnake)
	out.WriteString("(&self) -> ")
	out.WriteString(rustLocalInterfaceTraitObject(trait.name))
	out.WriteString(";\n")
	out.WriteString("    fn __go_as_any(&self) -> &dyn Any;\n")
	writeGoPrintTraitMethod(out)
	out.WriteString("    fn __go_eq_")
	out.WriteString(traitSnake)
	out.WriteString("(&self, other: ")
	out.WriteString(rustLocalInterfaceParamBare(trait.name))
	out.WriteString(") -> bool;\n")
	for i := 0; i < trait.iface.NumMethods(); i++ {
		writeAnonymousInterfaceTraitMethodSigFromTypes(out, trait.iface.Method(i))
	}
	out.WriteString("}\n\nimpl Clone for ")
	out.WriteString(rustLocalInterfaceTraitObject(trait.name))
	out.WriteString(" {\n")
	out.WriteString("    fn clone(&self) -> Self {\n")
	out.WriteString("        ")
	out.WriteString(trait.name)
	out.WriteString("::__go_clone_box_")
	out.WriteString(traitSnake)
	out.WriteString("(self.as_ref())\n")
	out.WriteString("    }\n")
	out.WriteString("}")

	for _, candidate := range trait.candidates {
		out.WriteString("\n\nimpl ")
		out.WriteString(trait.name)
		out.WriteString(" for ")
		out.WriteString(candidate.rustType)
		out.WriteString(" {\n")
		for i := 0; i < trait.iface.NumMethods(); i++ {
			writeLocalInterfaceForwardMethodFromTypes(out, trait.iface.Method(i), candidate.rustType)
		}
		writeAnonymousInterfaceSupportImpl(out, trait.name, candidate.rustType)
		out.WriteString("}")
	}
}

func writeAnonymousInterfaceTraitMethodSigFromTypes(out *strings.Builder, method *types.Func) {
	if method == nil {
		return
	}
	sig, ok := method.Type().(*types.Signature)
	if !ok {
		return
	}
	out.WriteString("    fn ")
	out.WriteString(ToSnakeCase(method.Name()))
	out.WriteString("(")
	if interfaceMethodRequiresMutableReceiver(method) {
		out.WriteString("&mut self")
	} else {
		out.WriteString("&self")
	}
	params := sig.Params()
	for j := 0; j < params.Len(); j++ {
		param := params.At(j)
		paramName := param.Name()
		if paramName == "" || paramName == "_" {
			paramName = fmt.Sprintf("__arg%d", j)
		}
		out.WriteString(", ")
		out.WriteString(RustLocalIdent(paramName))
		out.WriteString(": ")
		out.WriteString(goTypesParamTypeToRust(param.Type()))
	}
	out.WriteString(")")
	writeInterfaceMethodResultTypesFromFunc(out, method)
	out.WriteString(";\n")
}

func writeAnonymousInterfaceSupportImpl(out *strings.Builder, ifaceName, concreteType string) {
	TrackImport("Any")
	traitSnake := traitMethodSuffix(ifaceName)
	out.WriteString("    fn __go_clone_box_")
	out.WriteString(traitSnake)
	out.WriteString("(&self) -> ")
	out.WriteString(rustLocalInterfaceTraitObject(ifaceName))
	out.WriteString(" {\n")
	out.WriteString("        Box::new(self.clone()) as ")
	out.WriteString(rustLocalInterfaceTraitObject(ifaceName))
	out.WriteString("\n")
	out.WriteString("    }\n")
	out.WriteString("    fn __go_as_any(&self) -> &dyn Any {\n")
	out.WriteString("        self\n")
	out.WriteString("    }\n")
	out.WriteString("    fn __go_eq_")
	out.WriteString(traitSnake)
	out.WriteString("(&self, other: ")
	out.WriteString(rustLocalInterfaceParamBare(ifaceName))
	out.WriteString(") -> bool {\n")
	out.WriteString("        if let Some(__other) = other.__go_as_any().downcast_ref::<")
	out.WriteString(concreteType)
	out.WriteString(">() {\n")
	if localConcreteTypeCanUsePartialEq(concreteType) {
		out.WriteString("            self == __other\n")
	} else {
		out.WriteString("            false\n")
	}
	out.WriteString("        } else {\n")
	out.WriteString("            false\n")
	out.WriteString("        }\n")
	out.WriteString("    }\n")
}

func collectFunctionLocalInterfaces(file *ast.File) map[string]*ast.InterfaceType {
	if file == nil {
		return make(map[string]*ast.InterfaceType)
	}
	return analyzeTranspileFile(file, GetTypeInfo()).functionLocalInterfaces
}

func collectPackageInterfaceDecls(files []*ast.File) map[string]*ast.InterfaceType {
	interfaces := make(map[string]*ast.InterfaceType)
	for _, file := range files {
		if file == nil {
			continue
		}
		for _, decl := range file.Decls {
			genDecl, ok := decl.(*ast.GenDecl)
			if !ok || genDecl.Tok != token.TYPE {
				continue
			}
			for _, spec := range genDecl.Specs {
				typeSpec, ok := spec.(*ast.TypeSpec)
				if !ok {
					continue
				}
				if iface, ok := typeSpec.Type.(*ast.InterfaceType); ok {
					interfaces[typeSpec.Name.Name] = iface
				}
			}
		}
	}
	return interfaces
}

func sourceAllowsInterfaceAssertionCandidate(candidate types.Type, source types.Type) bool {
	if source == nil {
		return true
	}
	source = types.Unalias(source)
	if iface, ok := source.Underlying().(*types.Interface); ok {
		if iface.NumMethods() == 0 {
			return true
		}
		iface.Complete()
		return types.Implements(candidate, iface)
	}
	return types.AssignableTo(candidate, source)
}

// isBridgedUnexportedType reports whether obj is an unexported type of a
// standard-library package that is not translated from source, as fmt's pp
// and os's fileWithoutReadFrom are. The bridge that stands in for the
// package never hands the program one, and its stub has none of the
// translated packages' traits, so it is no candidate for an assertion.
func isBridgedUnexportedType(obj *types.TypeName) bool {
	if obj == nil || obj.Exported() || obj.Pkg() == nil {
		return false
	}
	path := obj.Pkg().Path()
	return isStdlibPackage(path) && !isSourceMappedPackagePath(path)
}

func localInterfaceAssertionCandidates(ifaceType *types.Interface, sourceType types.Type) []localInterfaceAssertionCandidate {
	typeInfo := GetTypeInfo()
	if typeInfo == nil || ifaceType == nil {
		return nil
	}
	ifaceType.Complete()
	seen := make(map[string]bool)
	var candidates []localInterfaceAssertionCandidate
	recordNamed := func(named *types.Named) {
		if named == nil || named.Obj() == nil {
			return
		}
		if _, isInterface := named.Underlying().(*types.Interface); isInterface {
			return
		}
		if sourceMappedDeclIsPruned(named.Obj()) || isBridgedUnexportedType(named.Obj()) {
			return
		}
		forms := []types.Type{named, types.NewPointer(named)}
		var matchedForm types.Type
		for _, form := range forms {
			if types.Implements(form, ifaceType) && sourceAllowsInterfaceAssertionCandidate(form, sourceType) {
				matchedForm = form
				break
			}
		}
		if matchedForm == nil {
			return
		}
		rustType := localInterfaceAssertionCandidateRustType(named, matchedForm, sourceType)
		if _, isPointerForm := types.Unalias(matchedForm).(*types.Pointer); isPointerForm && rustType == goTypesNamedTypeToRust(named) && sourceMappedPointerWrapperImplementsImportedInterface(named, ifaceType) {
			// *T implements an interface of a package T's package imports,
			// such as *bytes.Buffer and io.StringWriter: T's package
			// writes the pointer newtype that implements its trait, and a
			// T value itself does not.
			rustType = sourceMappedPointerWrapperTypeName(named)
		}
		if rustType == "" || seen[rustType] {
			return
		}
		external := typeInfo.pkg == nil || named.Obj().Pkg() != typeInfo.pkg
		if external && rustTypeIsBuiltinValue(rustType) {
			// A package type the stubs lower to a Rust builtin, such as
			// strings.Builder as String, has no Rust type of its own: a
			// downcast to String also matches every Go string, and String
			// does not implement the program's interface trait.
			return
		}
		seen[rustType] = true
		candidates = append(candidates, localInterfaceAssertionCandidate{
			rustType: rustType,
			external: external,
			typ:      matchedForm,
		})
	}
	visitPackage := func(pkg *types.Package) {
		if pkg == nil || pkg.Scope() == nil {
			return
		}
		for _, name := range pkg.Scope().Names() {
			obj, ok := pkg.Scope().Lookup(name).(*types.TypeName)
			if !ok {
				continue
			}
			if named, ok := types.Unalias(obj.Type()).(*types.Named); ok {
				recordNamed(named)
			}
		}
	}
	visitPackage(typeInfo.pkg)
	if typeInfo.pkg != nil {
		for _, pkg := range typeInfo.pkg.Imports() {
			visitPackage(pkg)
		}
	}
	slices.SortFunc(candidates, func(a, b localInterfaceAssertionCandidate) int {
		return strings.Compare(a.rustType, b.rustType)
	})
	return candidates
}

// rustTypeIsBuiltinValue reports whether rustType is a Rust builtin that Go's
// own basic types and slices also lower to.
func rustTypeIsBuiltinValue(rustType string) bool {
	switch rustType {
	case "String", "bool", "char", "i8", "i16", "i32", "i64", "i128", "isize",
		"u8", "u16", "u32", "u64", "u128", "usize", "f32", "f64":
		return true
	}
	return strings.HasPrefix(rustType, "Vec<") || strings.HasPrefix(rustType, "GoSlice<")
}

func localInterfaceAssertionCandidateRustType(named *types.Named, matchedForm types.Type, sourceType types.Type) string {
	rustType := goTypesNamedTypeToRust(named)
	if named == nil || named.Obj() == nil {
		return rustType
	}
	if _, ok := types.Unalias(matchedForm).(*types.Pointer); !ok {
		return rustType
	}
	if isGoErrorType(sourceType) {
		return rustType
	}
	typeInfo := GetTypeInfo()
	if typeInfo != nil && typeInfo.pkg != nil && named.Obj().Pkg() == typeInfo.pkg {
		return pointerLocalInterfaceWrapperNameForUse(named.Obj().Name(), "")
	}
	if sourceMappedPointerWrapperAvailable(named) {
		return sourceMappedPointerWrapperTypeName(named)
	}
	return rustType
}

func sourceMappedPointerWrapperAvailable(named *types.Named) bool {
	if named == nil || named.Obj() == nil || named.Obj().Pkg() == nil {
		return false
	}
	pkg := named.Obj().Pkg()
	if !isSourceMappedPackagePath(pkg.Path()) || pkg.Scope() == nil {
		return false
	}
	ptr := types.NewPointer(named)
	for _, name := range pkg.Scope().Names() {
		obj, ok := pkg.Scope().Lookup(name).(*types.TypeName)
		if !ok {
			continue
		}
		ifaceNamed, ok := types.Unalias(obj.Type()).(*types.Named)
		if !ok {
			continue
		}
		iface, ok := ifaceNamed.Underlying().(*types.Interface)
		if !ok || iface.NumMethods() == 0 {
			continue
		}
		iface.Complete()
		if types.Implements(ptr, iface) {
			return true
		}
	}
	if crossPackagePointerWrapperTypes[pkg.Path()][named.Obj().Name()] {
		return true
	}
	// The package writes the newtype for an interface of a package it
	// imports that the pointer implements too
	// (recordImportedInterfaceImplsFromPackageImports), as bufio does for
	// io.Reader and *bufio.Reader, and for a conversion of the pointer the
	// program makes to an interface of a package it does not import.
	if sourceMappedDeclIsPruned(named.Obj()) {
		return false
	}
	for _, imported := range pkg.Imports() {
		if imported == nil || imported.Scope() == nil {
			continue
		}
		for _, name := range imported.Scope().Names() {
			obj, ok := imported.Scope().Lookup(name).(*types.TypeName)
			if !ok {
				continue
			}
			_, iface, ok := importedTranspiledInterfaceFromType(obj.Type())
			if !ok {
				continue
			}
			iface.Complete()
			if types.Implements(ptr, iface) {
				return true
			}
		}
	}
	for _, conversion := range crossPackageImplsByTypePackage[pkg.Path()] {
		if convPtr, ok := conversion.concrete.(*types.Pointer); ok && types.Identical(convPtr.Elem(), named) {
			return true
		}
	}
	return false
}

// sourceMappedPointerWrapperImplementsImportedInterface reports whether a
// source-translated package writes a pointer newtype for named that
// implements iface: iface is one of the named interfaces of named's package
// or of a package it imports, and *named implements it.
func sourceMappedPointerWrapperImplementsImportedInterface(named *types.Named, iface *types.Interface) bool {
	if named == nil || named.Obj() == nil || named.Obj().Pkg() == nil || iface == nil || iface.NumMethods() == 0 {
		return false
	}
	concretePkg := named.Obj().Pkg()
	if !isSourceMappedPackagePath(concretePkg.Path()) {
		return false
	}
	ptr := types.NewPointer(named)
	if !types.Implements(ptr, iface) {
		return false
	}
	if crossPackagePointerImplWrittenFor(named, iface) {
		return true
	}
	pkgs := append([]*types.Package{concretePkg}, concretePkg.Imports()...)
	for _, pkg := range pkgs {
		if pkg == nil || pkg.Scope() == nil {
			continue
		}
		for _, name := range pkg.Scope().Names() {
			obj, ok := pkg.Scope().Lookup(name).(*types.TypeName)
			if !ok {
				continue
			}
			candidate, ok := types.Unalias(obj.Type()).Underlying().(*types.Interface)
			if !ok || !types.Identical(candidate, iface) {
				continue
			}
			// The package writes the newtype for an interface of an
			// imported package only when that interface is translated, as
			// recordImportedPointerInterfaceImplByName records it: not for
			// runtime's stringer, say, which *time.Location also has.
			if pkg != concretePkg {
				named, ok := types.Unalias(obj.Type()).(*types.Named)
				if !ok {
					continue
				}
				if _, _, ok := importedTranspiledInterfaceFromType(named); !ok {
					continue
				}
			}
			return true
		}
	}
	return false
}

func sourceMappedPointerWrapperAvailableForInterface(named *types.Named, expected types.Type) bool {
	if named == nil || named.Obj() == nil || named.Obj().Pkg() == nil || expected == nil {
		return false
	}
	concretePkg := named.Obj().Pkg()
	if !isSourceMappedPackagePath(concretePkg.Path()) {
		return false
	}
	iface, ok := types.Unalias(expected).Underlying().(*types.Interface)
	if !ok || iface.NumMethods() == 0 {
		return false
	}
	expectedNamed, ok := types.Unalias(expected).(*types.Named)
	if !ok || expectedNamed.Obj() == nil || expectedNamed.Obj().Pkg() == nil {
		return false
	}
	// The interface may belong to the package being translated, which then
	// writes the impl for the pointer newtype itself (see
	// externalLocalInterfaceImpls): go/types implements its positioner for
	// *ast.CallExpr and the other go/ast nodes it passes around. The value
	// boxed must be that newtype, the pointer, as in Go.
	if typeInfo := GetTypeInfo(); typeInfo != nil && expectedNamed.Obj().Pkg() == typeInfo.pkg {
		ctx := GetTranspileContext()
		if ctx == nil || ctx.Package == nil {
			return false
		}
		impl, ok := ctx.Package.ExternalLocalInterfaceImpls[expectedNamed.Obj().Name()][sourceMappedPointerWrapperTypeName(named)]
		return ok && impl.sourcePointerWrapper
	}
	importsInterfacePackage := expectedNamed.Obj().Pkg() == concretePkg
	for _, importedPkg := range concretePkg.Imports() {
		if importedPkg == expectedNamed.Obj().Pkg() {
			importsInterfacePackage = true
			break
		}
	}
	if !importsInterfacePackage {
		if crossPackageInterfacePackageImplWritten(named, expectedNamed, true) {
			return sourceMappedPointerWrapperAvailable(named)
		}
		return crossPackageImplWritten(named, expectedNamed, true)
	}
	iface.Complete()
	return types.Implements(types.NewPointer(named), iface)
}

func localInterfaceAssertionTarget(e *ast.TypeAssertExpr) (string, *types.Interface, types.Type, []localInterfaceAssertionCandidate, bool) {
	if e == nil || e.Type == nil {
		return "", nil, nil, nil, false
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		return "", nil, nil, nil, false
	}
	targetType, targetOK := typeInfoTypeForTypeExpr(e.Type)
	if !targetOK {
		targetType = typeInfo.GetType(e.Type)
	}
	if isGoErrorType(targetType) {
		return "", nil, nil, nil, false
	}
	sourceType := typeInfo.GetType(e.X)
	ifaceName, ok := localNamedInterfaceTypeNameFromTypes(targetType)
	if !ok && isNonEmptyInterfaceType(sourceType) {
		ifaceName, ok = transpiledNamedInterfaceTypeNameFromTypes(targetType)
	}
	if !ok {
		if ident, identOK := e.Type.(*ast.Ident); identOK && IsInterfaceType(ident.Name) {
			ifaceName = ident.Name
			ok = true
		}
	}
	if !ok {
		return "", nil, nil, nil, false
	}
	named, ok := types.Unalias(targetType).(*types.Named)
	if !ok {
		return "", nil, nil, nil, false
	}
	ifaceType, ok := named.Underlying().(*types.Interface)
	if !ok || ifaceType.NumMethods() == 0 {
		return "", nil, nil, nil, false
	}
	candidates := withAnyPointerHandleCandidates(withPointerFormCandidates(localInterfaceAssertionCandidates(ifaceType, sourceType), targetType, ifaceType, sourceType), sourceType)
	return ifaceName, ifaceType, sourceType, candidates, true
}

// withAnyPointerHandleCandidates adds, when the source is an interface{},
// a candidate for the handle of each pointer whose wrapper implements the
// interface: an interface{} holds a pointer as its handle, as &T and a
// pointer taken out of one of the program's interfaces are boxed (#523).
// withPointerFormCandidates adds *T beside each of the package's types T
// among candidates for target, one of the package's interfaces.
// localInterfaceAssertionCandidates names one form per type, but an
// interface value holds a *T as a payload of its own, the pointer wrapper
// (in an interface{}, the pointer's handle), and *T's method set has T's
// methods: a *T stored in an interface asserts to target too.
func withPointerFormCandidates(candidates []localInterfaceAssertionCandidate, target types.Type, iface *types.Interface, sourceType types.Type) []localInterfaceAssertionCandidate {
	if iface == nil || sourceType == nil || isGoErrorType(sourceType) {
		return candidates
	}
	if _, ok := localNamedInterfaceTypeNameFromTypes(target); !ok {
		return candidates
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.pkg == nil {
		return candidates
	}
	seen := make(map[string]bool, len(candidates))
	for _, candidate := range candidates {
		seen[candidate.rustType] = true
	}
	extended := candidates
	for _, candidate := range candidates {
		named, ok := types.Unalias(candidate.typ).(*types.Named)
		if !ok || candidate.external || named.Obj() == nil || named.Obj().Pkg() != typeInfo.pkg {
			continue
		}
		if named.TypeParams().Len() > 0 || named.TypeArgs().Len() > 0 {
			continue
		}
		switch named.Underlying().(type) {
		case *types.Signature, *types.Interface:
			// A defined func type gets no pointer wrapper.
			continue
		}
		ptr := types.NewPointer(named)
		if !types.Implements(ptr, iface) || !sourceAllowsInterfaceAssertionCandidate(ptr, sourceType) {
			continue
		}
		rustType := localInterfaceAssertionCandidateRustType(named, ptr, sourceType)
		if rustType == "" || rustType == candidate.rustType || seen[rustType] {
			continue
		}
		seen[rustType] = true
		extended = append(extended, localInterfaceAssertionCandidate{
			rustType: rustType,
			typ:      ptr,
		})
	}
	return extended
}

func withAnyPointerHandleCandidates(candidates []localInterfaceAssertionCandidate, sourceType types.Type) []localInterfaceAssertionCandidate {
	if sourceType == nil || !isEmptyInterfaceType(sourceType) {
		return candidates
	}
	extended := append([]localInterfaceAssertionCandidate(nil), candidates...)
	for _, candidate := range candidates {
		ptr, ok := types.Unalias(candidate.typ).(*types.Pointer)
		if !ok || candidate.handleWrapper != "" || candidateIsOpenGeneric(candidate) {
			continue
		}
		named, ok := types.Unalias(ptr.Elem()).(*types.Named)
		if !ok || candidate.rustType == goTypesNamedTypeToRust(named) {
			continue
		}
		handle, ok := anyCloneRustType(candidate.typ)
		if !ok || handle == candidate.rustType {
			continue
		}
		extended = append(extended, localInterfaceAssertionCandidate{
			rustType:      handle,
			external:      candidate.external,
			typ:           candidate.typ,
			handleWrapper: candidate.rustType,
		})
	}
	return extended
}

// anonInterfaceMethodSet returns the *types.Interface for a type expression that
// denotes an anonymous (non-named) interface carrying at least one method, such
// as `interface{ Name() string }`. Named interfaces (handled by the trait-object
// path) and empty interfaces (handled as Box<dyn Any>) return false so the
// caller keeps its existing behavior.
func anonInterfaceMethodSet(typeExpr ast.Expr) (*types.Interface, bool) {
	if typeExpr == nil {
		return nil, false
	}
	if _, ok := typeExpr.(*ast.InterfaceType); !ok {
		return nil, false
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		return nil, false
	}
	typ := typeInfo.GetType(typeExpr)
	if typ == nil {
		return nil, false
	}
	if isGoErrorType(typ) {
		return nil, false
	}
	// A non-named interface literal has no *types.Named wrapper; its type is the
	// *types.Interface itself (the named-interface path covers the Named case).
	iface, ok := types.Unalias(typ).(*types.Interface)
	if !ok || iface.NumMethods() == 0 {
		return nil, false
	}
	return iface, true
}

// anonInterfaceAssertionTarget resolves a type-assertion whose target is an
// anonymous interface literal with methods (e.g. `x.(interface{ Name() string })`)
// to its structural candidates against the source. The named-interface path
// (localInterfaceAssertionTarget) covers `*types.Named` interfaces; this covers
// the unnamed method-set form that otherwise lowered to a soft `Unknown`/`Box<dyn Any>`.
func anonInterfaceAssertionTarget(e *ast.TypeAssertExpr) (sourceType types.Type, iface *types.Interface, candidates []localInterfaceAssertionCandidate, ok bool) {
	if e == nil || e.Type == nil {
		return nil, nil, nil, false
	}
	iface, ok = anonInterfaceMethodSet(e.Type)
	if !ok {
		return nil, nil, nil, false
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		return nil, nil, nil, false
	}
	sourceType = typeInfo.GetType(e.X)
	candidates = localInterfaceAssertionCandidates(iface, sourceType)
	return sourceType, iface, candidates, true
}

func collectExternalLocalInterfaceImpls(file *ast.File, interfaces map[string]*ast.InterfaceType) map[string]map[string]externalLocalInterfaceImpl {
	typeInfo := GetTypeInfo()
	if file == nil || typeInfo == nil || typeInfo.pkg == nil {
		return nil
	}
	return analyzeTranspileFile(file, typeInfo).externalLocalInterfaceImpls(interfaces)
}

func typeMethodsImplementTypesInterface(typeMethods []*ast.FuncDecl, iface *types.Interface) bool {
	if iface == nil {
		return false
	}
	for i := 0; i < iface.NumMethods(); i++ {
		methodName := iface.Method(i).Name()
		found := false
		for _, typeMethod := range typeMethods {
			if typeMethod.Name.Name == methodName {
				found = true
				break
			}
		}
		if !found {
			return false
		}
	}
	return true
}

func currentPackageNamedType(typeName string) (*types.Named, bool) {
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.pkg == nil || typeInfo.pkg.Scope() == nil {
		return nil, false
	}
	obj, ok := typeInfo.pkg.Scope().Lookup(typeName).(*types.TypeName)
	if !ok {
		return nil, false
	}
	named, ok := types.Unalias(obj.Type()).(*types.Named)
	return named, ok
}

func currentPackageTypeImplementsInterface(typeName string, iface *types.Interface) bool {
	named, ok := currentPackageNamedType(typeName)
	if !ok || iface == nil {
		return false
	}
	iface.Complete()
	if types.Implements(named, iface) {
		return true
	}
	return types.Implements(types.NewPointer(named), iface)
}

// currentPackageValueImplementsInterface reports whether a value of the
// package's type typeName, not only a pointer to one, implements iface.
func currentPackageValueImplementsInterface(typeName string, iface *types.Interface) bool {
	named, ok := currentPackageNamedType(typeName)
	if !ok || iface == nil {
		return false
	}
	iface.Complete()
	return types.Implements(named, iface)
}

// interfaceReachesForeignTrait reports whether iface embeds, directly or
// through this package's interfaces, an interface of another package
// translated from source, whose trait is then a supertrait of iface's.
func interfaceReachesForeignTrait(iface *types.Interface) bool {
	seen := map[*types.Interface]bool{}
	var walk func(iface *types.Interface) bool
	walk = func(iface *types.Interface) bool {
		if iface == nil || seen[iface] {
			return false
		}
		seen[iface] = true
		for i := 0; i < iface.NumEmbeddeds(); i++ {
			named, ok := types.Unalias(iface.EmbeddedType(i)).(*types.Named)
			if !ok || !types.IsInterface(named) {
				continue
			}
			name, ok := transpiledNamedInterfaceTypeNameFromTypes(named)
			if !ok {
				continue
			}
			local := localInterfaceTypesByName(name)
			if local == nil {
				return true
			}
			if walk(local) {
				return true
			}
		}
		return false
	}
	return walk(iface)
}

// promotedInterfaceMethods names the methods of iface that a value of the
// package's struct typeName has only by promotion from an embedded field,
// when the value implements iface with them and its own methods. The
// struct's impl writes a forwarder for each promoted method. It is nil
// when the struct has no such method, or does not implement iface.
func promotedInterfaceMethods(typeName string, ownMethods []*ast.FuncDecl, iface *types.Interface) map[string]bool {
	return promotedInterfaceMethodsFor(typeName, ownMethods, iface, false)
}

// promotedInterfaceMethodsFor is promotedInterfaceMethods for a value of
// typeName, or for a pointer to one when pointer is set.
func promotedInterfaceMethodsFor(typeName string, ownMethods []*ast.FuncDecl, iface *types.Interface, pointer bool) map[string]bool {
	if iface == nil {
		return nil
	}
	if pointer && !currentPackagePointerImplementsInterface(typeName, iface) || !pointer && !currentPackageValueImplementsInterface(typeName, iface) {
		return nil
	}
	named, ok := currentPackageNamedType(typeName)
	if !ok {
		return nil
	}
	if _, isStruct := named.Underlying().(*types.Struct); !isStruct {
		return nil
	}
	var promoted map[string]bool
	for i := 0; i < iface.NumMethods(); i++ {
		name := iface.Method(i).Name()
		if methodDeclByName(ownMethods, name) != nil {
			continue
		}
		obj, index, _ := types.LookupFieldOrMethod(named, pointer, named.Obj().Pkg(), name)
		if _, isFunc := obj.(*types.Func); !isFunc || len(index) < 2 {
			return nil
		}
		if promoted == nil {
			promoted = map[string]bool{}
		}
		promoted[name] = true
	}
	return promoted
}

func currentPackagePointerImplementsInterface(typeName string, iface *types.Interface) bool {
	named, ok := currentPackageNamedType(typeName)
	if !ok || iface == nil {
		return false
	}
	iface.Complete()
	return types.Implements(types.NewPointer(named), iface)
}

func typeAliasSkipsLocalImpl(typeName string) bool {
	return IsTypeAlias(typeName) && !IsFunctionTypeAlias(typeName)
}

// explicitInterfaceMethods are the methods an interface's own trait
// declares: its explicit methods but those an embedded trait declares, and
// those of an embedded interface from a
// stub-backed package, whose interface is a struct and no supertrait
// (writeStubEmbeddedInterfaceMethods).
func explicitInterfaceMethods(iface *types.Interface) []*types.Func {
	if iface == nil {
		return nil
	}
	methods := make([]*types.Func, 0, iface.NumExplicitMethods())
	seen := map[string]bool{}
	for i := 0; i < iface.NumExplicitMethods(); i++ {
		method := iface.ExplicitMethod(i)
		if embeddedTraitHasMethod(iface, method.Name()) {
			// Listed again after an embedded interface that has it: that
			// interface's trait declares it.
			continue
		}
		methods = append(methods, method)
		seen[method.Name()] = true
	}
	for i := 0; i < iface.NumEmbeddeds(); i++ {
		named, ok := types.Unalias(iface.EmbeddedType(i)).(*types.Named)
		if !ok || named.Obj() == nil || named.Obj().Pkg() == nil || !isStubBackedStdlibPackagePath(named.Obj().Pkg().Path()) {
			continue
		}
		embedded, ok := named.Underlying().(*types.Interface)
		if !ok {
			continue
		}
		for j := 0; j < embedded.NumMethods(); j++ {
			if method := embedded.Method(j); !seen[method.Name()] {
				seen[method.Name()] = true
				methods = append(methods, method)
			}
		}
	}
	return methods
}

func methodDeclByName(typeMethods []*ast.FuncDecl, name string) *ast.FuncDecl {
	for _, method := range typeMethods {
		if method.Name.Name == name {
			return method
		}
	}
	return nil
}

func collectPackageMethods(files []*ast.File) map[string][]*ast.FuncDecl {
	methods := make(map[string][]*ast.FuncDecl)
	for _, file := range files {
		if file == nil {
			continue
		}
		for _, decl := range file.Decls {
			fn, ok := decl.(*ast.FuncDecl)
			if !ok || fn.Recv == nil || len(fn.Recv.List) == 0 || fn.Name.Name == "_" {
				continue
			}
			recvType := getReceiverType(fn.Recv.List[0].Type)
			methods[recvType] = append(methods[recvType], fn)
		}
	}
	return methods
}

func writeExternalLocalInterfaceMethod(out *strings.Builder, ifaceName string, methodName string, funcType *ast.FuncType, impl externalLocalInterfaceImpl, methodObj *types.Func) {
	out.WriteString("    fn ")
	out.WriteString(ToSnakeCase(methodName))
	mutableReceiver := interfaceTraitMethodRequiresMutableReceiver(ifaceName, methodName, methodObj)
	if mutableReceiver {
		out.WriteString("(&mut self")
	} else {
		out.WriteString("(&self")
	}
	argNames := make([]string, 0)
	if funcType.Params != nil {
		argIndex := 0
		for _, param := range funcType.Params.List {
			names := param.Names
			if len(names) == 0 {
				names = []*ast.Ident{ast.NewIdent(fmt.Sprintf("arg%d", argIndex))}
			}
			for _, name := range names {
				argNames = append(argNames, RustLocalIdent(name.Name))
				out.WriteString(", ")
				out.WriteString(RustLocalIdent(name.Name))
				out.WriteString(": ")
				out.WriteString(GoTypeToRustParam(param.Type))
				argIndex++
			}
		}
	}
	out.WriteString(")")
	if methodObj != nil {
		writeInterfaceMethodResultTypesFromFunc(out, methodObj)
	} else {
		writeFunctionResultTypes(out, funcType)
	}
	out.WriteString(" {\n")
	if impl.sourcePointerWrapper {
		methodRustName := RustFunctionName(methodName)
		if methodObj != nil {
			methodRustName = rustMethodNameForTypesFunc(methodObj)
		}
		receiverBorrowMutable := mutableReceiver || externalLocalInterfacePointeeMethodRequiresMutableReceiver(impl, methodName)
		out.WriteString("        {\n")
		if importedPointerTypeMethodTakesReceiverHandle(impl.sourcePkgPath, impl.sourceTypeName, methodName) {
			// The method takes the handle it is called on; the call holds
			// no borrow of it, which the method's own use would conflict
			// with.
			var hinted strings.Builder
			writeReceiverHandleHintedPointer(&hinted, "self.0", receiverBorrowMutable)
			out.WriteString("            ")
			out.WriteString(strings.TrimRight(hinted.String(), " "))
			out.WriteString("\n            let __recv = unsafe { ")
			if receiverBorrowMutable {
				out.WriteString("&mut *__recv_ptr")
			} else {
				out.WriteString("&*__recv_ptr")
			}
			out.WriteString(" };\n")
		} else {
			writePointerWrapperReceiverRef(out, "            ", impl.sourcePointeeRustType, receiverBorrowMutable)
		}
		out.WriteString("            ")
		out.WriteString(impl.sourcePointeeRustType)
		out.WriteString("::")
		out.WriteString(methodRustName)
		out.WriteString("(__recv")
		for _, argName := range argNames {
			out.WriteString(", ")
			out.WriteString(argName)
		}
		out.WriteString(")\n")
		out.WriteString("        }\n")
		out.WriteString("    }\n")
		return
	}
	if impl.sourceIsStub {
		writeStubInterfaceMethodCall(out, methodName, argNames, impl, methodObj)
		return
	}
	out.WriteString("        ")
	if impl.sourceIsInterface {
		out.WriteString("(**self).")
	} else if impl.sourcePointeeRustType != "" {
		// The type's own method is called by its path: self.string() would
		// find the trait's string first, through the &mut self receiver,
		// and call itself.
		out.WriteString("<")
		out.WriteString(impl.sourcePointeeRustType)
		out.WriteString(">::")
		out.WriteString(ToSnakeCase(methodName))
		out.WriteString("(self")
		for _, argName := range argNames {
			out.WriteString(", ")
			out.WriteString(argName)
		}
		out.WriteString(")\n")
		out.WriteString("    }\n")
		return
	} else {
		out.WriteString("self.")
	}
	out.WriteString(ToSnakeCase(methodName))
	out.WriteString("(")
	for i, argName := range argNames {
		if i > 0 {
			out.WriteString(", ")
		}
		out.WriteString(argName)
	}
	out.WriteString(")\n")
	out.WriteString("    }\n")
}

// writeStubInterfaceMethodCall writes the body of an interface method that
// a bridged type implements: a call to its stub method, whose results are
// the trait's, an int bare and an error in its cell.
func writeStubInterfaceMethodCall(out *strings.Builder, methodName string, argNames []string, impl externalLocalInterfaceImpl, methodObj *types.Func) {
	var results *types.Tuple
	if methodObj != nil {
		if sig, ok := methodObj.Type().(*types.Signature); ok {
			results = sig.Results()
		}
	}
	// The stub method is called by its path: self.read(p) would find the
	// trait's own read first, through the &mut self receiver.
	out.WriteString("        let __stub_result = ")
	out.WriteString(impl.sourcePointeeRustType)
	out.WriteString("::")
	out.WriteString(ToSnakeCase(methodName))
	out.WriteString("(self")
	for _, argName := range argNames {
		out.WriteString(", ")
		out.WriteString(argName)
	}
	out.WriteString(");\n")
	if results == nil || results.Len() == 0 {
		out.WriteString("        let _ = __stub_result;\n")
		out.WriteString("    }\n")
		return
	}
	inIO := false
	if typeInfo := GetTypeInfo(); typeInfo != nil && typeInfo.pkg != nil {
		inIO = typeInfo.pkg.Path() == "io"
	}
	unwrapResult := func(name string, typ types.Type) string {
		if isGoErrorType(typ) {
			if !inIO {
				return name
			}
			// The stub's end of input is io's own EOF, the value callers
			// compare with.
			var b strings.Builder
			b.WriteString("{ let __err = ")
			b.WriteString(name)
			b.WriteString("; let __is_eof = __err")
			WriteBorrowMethod(&b, false)
			b.WriteString(".as_ref().map_or(false, |__e| __e.downcast_ref::<go2rust_stdlib_stubs::GoStubEOF>().is_some()); if __is_eof { ")
			// A cell of its own holding EOF's value: the caller may write
			// to its error variable's cell, which must not be EOF's.
			b.WriteString(GetOuterWrapperType() + "::new(" + GetInnerWrapperType() + "::new((*EOF")
			WriteBorrowMethod(&b, false)
			b.WriteString(").clone()))")
			b.WriteString(" } else { __err } }")
			return b.String()
		}
		return name
	}
	if results.Len() == 1 {
		out.WriteString("        ")
		out.WriteString(unwrapResult("__stub_result", results.At(0).Type()))
		out.WriteString("\n    }\n")
		return
	}
	out.WriteString("        let (")
	for i := 0; i < results.Len(); i++ {
		if i > 0 {
			out.WriteString(", ")
		}
		out.WriteString(fmt.Sprintf("__stub_result_%d", i))
	}
	out.WriteString(") = __stub_result;\n        (")
	for i := 0; i < results.Len(); i++ {
		if i > 0 {
			out.WriteString(", ")
		}
		out.WriteString(unwrapResult(fmt.Sprintf("__stub_result_%d", i), results.At(i).Type()))
	}
	out.WriteString(")\n    }\n")
}

func externalLocalInterfacePointeeMethodRequiresMutableReceiver(impl externalLocalInterfaceImpl, methodName string) bool {
	if !impl.sourcePointerWrapper || impl.sourcePkgPath == "" || impl.sourceTypeName == "" || methodName == "" {
		return false
	}
	key := packageMethodReceiverMutabilityKey(impl.sourcePkgPath, impl.sourceTypeName, methodName)
	mutable, ok := packageMethodReceiverMutability[key]
	return ok && mutable
}

func writeExternalLocalInterfaceSupportImpl(out *strings.Builder, ifaceName, concreteType string, ifaceType *types.Interface) {
	TrackImport("Any")
	traitSnake := traitMethodSuffix(ifaceName)
	out.WriteString("    fn __go_clone_box_")
	out.WriteString(traitSnake)
	out.WriteString("(&self) -> ")
	out.WriteString(rustLocalInterfaceTraitObject(ifaceName))
	out.WriteString(" {\n")
	out.WriteString("        Box::new(self.clone()) as ")
	out.WriteString(rustLocalInterfaceTraitObject(ifaceName))
	out.WriteString("\n")
	out.WriteString("    }\n")
	if !interfaceTypeHasNamedEmbedded(ifaceType) {
		out.WriteString("    fn __go_as_any(&self) -> &dyn Any {\n")
		out.WriteString("        self\n")
		out.WriteString("    }\n")
	}
	out.WriteString("    fn __go_eq_")
	out.WriteString(traitSnake)
	out.WriteString("(&self, other: ")
	out.WriteString(rustLocalInterfaceParamBare(ifaceName))
	out.WriteString(") -> bool {\n")
	out.WriteString("        if let Some(_other) = ")
	out.WriteString(goAsAnyCall(goAsAnyQualifyingTraitFor(ifaceName, ifaceType), "other", "other"))
	out.WriteString(".downcast_ref::<")
	out.WriteString(concreteType)
	out.WriteString(">() {\n")
	out.WriteString("            false\n")
	out.WriteString("        } else {\n")
	out.WriteString("            false\n")
	out.WriteString("        }\n")
	out.WriteString("    }\n")
}

func filterExternalLocalInterfaceImplsForInterfaces(impls map[string]map[string]externalLocalInterfaceImpl, interfaces map[string]*ast.InterfaceType) map[string]map[string]externalLocalInterfaceImpl {
	if len(impls) == 0 || len(interfaces) == 0 {
		return nil
	}
	filtered := make(map[string]map[string]externalLocalInterfaceImpl)
	for ifaceName, implsByType := range impls {
		ifaceAST, ok := interfaces[ifaceName]
		if !ok {
			continue
		}
		for concreteType, impl := range implsByType {
			impl.ifaceAST = ifaceAST
			if filtered[ifaceName] == nil {
				filtered[ifaceName] = make(map[string]externalLocalInterfaceImpl)
			}
			filtered[ifaceName][concreteType] = impl
		}
	}
	return filtered
}

func mergeExternalLocalInterfaceImpls(dst, src map[string]map[string]externalLocalInterfaceImpl) map[string]map[string]externalLocalInterfaceImpl {
	if len(src) == 0 {
		return dst
	}
	if dst == nil {
		dst = make(map[string]map[string]externalLocalInterfaceImpl)
	}
	for ifaceName, implsByType := range src {
		if dst[ifaceName] == nil {
			dst[ifaceName] = make(map[string]externalLocalInterfaceImpl)
		}
		for concreteType, impl := range implsByType {
			dst[ifaceName][concreteType] = impl
		}
	}
	return dst
}

func writeExternalLocalInterfaceImpls(out *strings.Builder, first *bool, impls map[string]map[string]externalLocalInterfaceImpl) {
	if len(impls) == 0 {
		return
	}
	var ifaceNames []string
	for ifaceName := range impls {
		ifaceNames = append(ifaceNames, ifaceName)
	}
	slices.Sort(ifaceNames)
	for _, ifaceName := range ifaceNames {
		// A source-translated package writes no trait for an interface its
		// program never reaches, so it writes no impl of one either.
		if typeInfo := GetTypeInfo(); typeInfo != nil && typeInfo.pkg != nil {
			if obj := typeInfo.pkg.Scope().Lookup(ifaceName); obj != nil && sourceMappedDeclIsPruned(obj) {
				continue
			}
		}
		var concreteTypes []string
		for concreteType := range impls[ifaceName] {
			concreteTypes = append(concreteTypes, concreteType)
		}
		slices.Sort(concreteTypes)
		for _, concreteType := range concreteTypes {
			impl := impls[ifaceName][concreteType]
			if impl.sourceIsStub {
				// The stub crate gets the type and the methods the impl
				// calls, as for any use of a bridged type.
				RegisterExternalTypeStub(concreteType)
				for methodName, sig := range impl.sourceMethods {
					RegisterExternalTypeStubMethod(concreteType, methodName, sig)
				}
			}
			if !*first {
				out.WriteString("\n\n")
			}
			*first = false
			out.WriteString("impl ")
			out.WriteString(rustInterfaceTraitName(ifaceName))
			out.WriteString(" for ")
			out.WriteString(concreteType)
			out.WriteString(" {\n")
			if impl.ifaceAST != nil {
				for _, method := range impl.ifaceAST.Methods.List {
					if len(method.Names) == 0 {
						continue
					}
					funcType, ok := method.Type.(*ast.FuncType)
					if !ok {
						continue
					}
					writeExternalLocalInterfaceMethod(out, ifaceName, method.Names[0].Name, funcType, impl, interfaceMethodByName(impl.ifaceType, method.Names[0].Name))
				}
			}
			writeExternalLocalInterfaceSupportImpl(out, ifaceName, concreteType, impl.ifaceType)
			out.WriteString("}")
		}
	}
}

// importedPackageName returns the name the package at path declares, as
// the package being translated imports it, or the path's last element.
func importedPackageName(packagePath string) string {
	if typeInfo := GetTypeInfo(); typeInfo != nil && typeInfo.pkg != nil {
		for _, imported := range typeInfo.pkg.Imports() {
			if imported.Path() == packagePath {
				return imported.Name()
			}
		}
	}
	parts := strings.Split(packagePath, "/")
	return parts[len(parts)-1]
}

// trackGoImport tracks a Go import statement
func trackGoImport(packagePath string, nameIdent *ast.Ident) {
	// Determine the alias (if any)
	var alias string
	if nameIdent != nil {
		if nameIdent.Name == "_" {
			// Blank import - ignore for now
			return
		}
		alias = nameIdent.Name
	} else {
		// The default name is the package's own: rand for math/rand/v2,
		// whose path ends in v2.
		alias = importedPackageName(packagePath)
	}

	// Track the import
	goPackageImports[alias] = packagePath

	// Check if it's an external package (not stdlib)
	if !isStdlibPackage(packagePath) {
		externalPackages[packagePath] = true
	}
}

func resolveStdlibPackageName(importName string) string {
	if packagePath, exists := goPackageImports[importName]; exists && isStdlibPackage(packagePath) {
		return packagePath
	}
	return importName
}

// resolveFieldAccess finds the path to access a field, considering embedded structs
func resolveFieldAccess(structType string, fieldName string) FieldAccessInfo {
	// Check if it's a direct field
	if structDef, exists := structDefs[structType]; exists {
		if _, isDirectField := structDef.Fields[fieldName]; isDirectField {
			return FieldAccessInfo{
				Found:      true,
				IsPromoted: false,
				FieldName:  ToSnakeCase(fieldName),
			}
		}

		// Check embedded types (recursively)
		for _, embeddedType := range structDef.EmbeddedTypes {
			// First check if the embedded type itself has the field
			if embeddedDef, exists := structDefs[embeddedType]; exists {
				if _, hasField := embeddedDef.Fields[fieldName]; hasField {
					// Field found directly in embedded struct
					return FieldAccessInfo{
						Found:        true,
						IsPromoted:   true,
						EmbeddedPath: []string{embeddedType},
						FieldName:    ToSnakeCase(fieldName),
					}
				}
			}

			// Recursively check fields promoted through the embedded type
			embeddedInfo := resolveFieldAccess(embeddedType, fieldName)
			if embeddedInfo.Found {
				// Field was found in nested embedded struct
				// Build the path through our embedded type
				path := []string{embeddedType}
				if embeddedInfo.IsPromoted {
					// Append the rest of the path
					path = append(path, embeddedInfo.EmbeddedPath...)
				}
				return FieldAccessInfo{
					Found:        true,
					IsPromoted:   true,
					EmbeddedPath: path,
					FieldName:    ToSnakeCase(fieldName),
				}
			}
		}
	}

	// Default: field not found, assume direct field access
	return FieldAccessInfo{
		Found:      false,
		IsPromoted: false,
		FieldName:  ToSnakeCase(fieldName),
	}
}

// collectPromotedMethods recursively collects all methods that should be promoted from embedded types
func collectPromotedMethods(structDef *StructDef, methods map[string][]*ast.FuncDecl, promoted map[string]struct {
	embeddedType string
	method       *ast.FuncDecl
}) {
	collectPromotedMethodsVisiting(structDef, methods, promoted, map[*StructDef]bool{})
}

// collectPromotedMethodsVisiting collects the methods structDef's embedded
// types promote. Structs can embed each other through pointers, type A
// struct{ *B } and type B struct{ *A }; a struct already being visited
// promotes nothing more, as its methods are reached less deep already.
func collectPromotedMethodsVisiting(structDef *StructDef, methods map[string][]*ast.FuncDecl, promoted map[string]struct {
	embeddedType string
	method       *ast.FuncDecl
}, visiting map[*StructDef]bool) {
	if visiting[structDef] {
		return
	}
	visiting[structDef] = true
	defer delete(visiting, structDef)
	// Check direct embedded types
	for _, embeddedType := range structDef.EmbeddedTypes {
		// Get methods from the embedded type
		if embeddedMethods, hasEmbedded := methods[embeddedType]; hasEmbedded {
			for _, embMethod := range embeddedMethods {
				// Only add if not already promoted (first embed wins)
				if _, exists := promoted[embMethod.Name.Name]; !exists {
					promoted[embMethod.Name.Name] = struct {
						embeddedType string
						method       *ast.FuncDecl
					}{
						embeddedType: embeddedType,
						method:       embMethod,
					}
				}
			}
		}

		// Recursively collect from embedded type's embedded types
		if embeddedDef, exists := structDefs[embeddedType]; exists {
			// Create a map for the embedded type's promoted methods
			embeddedPromoted := make(map[string]struct {
				embeddedType string
				method       *ast.FuncDecl
			})
			collectPromotedMethodsVisiting(embeddedDef, methods, embeddedPromoted, visiting)

			// Add these to our promoted methods (but they're promoted through the embedded type)
			for methodName, methodInfo := range embeddedPromoted {
				if _, exists := promoted[methodName]; !exists {
					// Note: we promote through the direct embedded type, not the nested one
					promoted[methodName] = struct {
						embeddedType string
						method       *ast.FuncDecl
					}{
						embeddedType: embeddedType, // Use the direct embedded type
						method:       methodInfo.method,
					}
				}
			}
		}
	}
}

// goSelectedPromotedMethods replaces the first-embed-wins pick of each
// promoted method with the one Go selects, when go/types can say: the
// shallowest, through the embedded field it is reached by. A name Go
// selects a field for, a method of another package for (a sync.RWMutex
// method, which collectExternalPromotedMethods forwards), or nothing for (two
// equally shallow) gets no forwarder of a package method. known is false
// when go/types could not say: the first-embed-wins picks are returned, and
// their forwarders must not run, as the pick may not be Go's.
func goSelectedPromotedMethods(structDef *StructDef, packageMethods map[string][]*ast.FuncDecl, promoted map[string]struct {
	embeddedType string
	method       *ast.FuncDecl
}) (selectedMethods map[string]struct {
	embeddedType string
	method       *ast.FuncDecl
}, known bool) {
	if len(promoted) == 0 {
		return promoted, true
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.pkg == nil || structDef == nil || structDef.ASTType == nil {
		return promoted, false
	}
	st, ok := types.Unalias(typeInfo.GetType(structDef.ASTType)).(*types.Struct)
	if !ok {
		return promoted, false
	}
	embeddedFieldNames := make(map[int]string)
	fieldIndex := 0
	for _, field := range structDef.ASTType.Fields.List {
		if len(field.Names) > 0 {
			fieldIndex += len(field.Names)
			continue
		}
		embeddedFieldNames[fieldIndex] = getEmbeddedFieldName(field.Type)
		fieldIndex++
	}
	declsByPos := make(map[token.Pos]*ast.FuncDecl)
	for _, decls := range packageMethods {
		for _, decl := range decls {
			declsByPos[decl.Name.Pos()] = decl
		}
	}
	selected := make(map[string]struct {
		embeddedType string
		method       *ast.FuncDecl
	}, len(promoted))
	for name := range promoted {
		obj, index, _ := types.LookupFieldOrMethod(st, true, typeInfo.pkg, name)
		fn, ok := obj.(*types.Func)
		if !ok || len(index) < 2 {
			continue
		}
		// The copies of a generic type's methods, one per instance, keep
		// the position of the original's name: the receiver's type tells
		// them apart.
		decl := promotedMethodDeclOfReceiver(fn, packageMethods)
		if decl == nil {
			decl = declsByPos[fn.Origin().Pos()]
		}
		embeddedType, ok := embeddedFieldNames[index[0]]
		if decl == nil || !ok {
			continue
		}
		selected[name] = struct {
			embeddedType string
			method       *ast.FuncDecl
		}{embeddedType: embeddedType, method: decl}
	}
	return selected, true
}

// promotedMethodDeclOfReceiver finds the declaration of fn among the
// methods of its receiver's type.
func promotedMethodDeclOfReceiver(fn *types.Func, packageMethods map[string][]*ast.FuncDecl) *ast.FuncDecl {
	sig, ok := fn.Type().(*types.Signature)
	if !ok || sig.Recv() == nil {
		return nil
	}
	recv := types.Unalias(sig.Recv().Type())
	if ptr, ok := recv.(*types.Pointer); ok {
		recv = types.Unalias(ptr.Elem())
	}
	named, ok := recv.(*types.Named)
	if !ok || named.Obj() == nil || named.TypeArgs().Len() > 0 {
		return nil
	}
	return methodDeclByName(packageMethods[named.Obj().Name()], fn.Name())
}

func writePromotedMethodForwarders(out *strings.Builder, structDefName string, structDef *StructDef, packageMethods map[string][]*ast.FuncDecl, existingMethodNames map[string]bool, existingRustMethodNames map[string]bool, methodCount *int) {
	if structDef == nil || methodCount == nil {
		return
	}
	if existingMethodNames == nil {
		existingMethodNames = make(map[string]bool)
	}
	if existingRustMethodNames == nil {
		existingRustMethodNames = make(map[string]bool)
	}

	promotedMethods := make(map[string]struct {
		embeddedType string
		method       *ast.FuncDecl
	})
	collectPromotedMethods(structDef, packageMethods, promotedMethods)
	promotedMethods, selectionKnown := goSelectedPromotedMethods(structDef, packageMethods, promotedMethods)
	unimplemented := ""
	if !selectionKnown {
		unimplemented = "type info required for selecting a promoted method"
	}

	var promotedMethodNames []string
	for methodName := range promotedMethods {
		promotedMethodNames = append(promotedMethodNames, methodName)
	}
	slices.Sort(promotedMethodNames)

	for _, methodName := range promotedMethodNames {
		methodInfo := promotedMethods[methodName]
		methodRustName := rustMethodName(methodInfo.method)
		if existingMethodNames[methodName] || existingRustMethodNames[methodRustName] {
			continue
		}
		if *methodCount > 0 {
			out.WriteString("\n")
		}
		generatePromotedMethodWithReason(out, methodInfo.method, structDefName, methodInfo.embeddedType, unimplemented)
		existingMethodNames[methodName] = true
		existingRustMethodNames[methodRustName] = true
		*methodCount = *methodCount + 1
	}

	for _, promotedMethod := range collectExternalPromotedMethods(structDefName, structDef, existingRustMethodNames) {
		if *methodCount > 0 {
			out.WriteString("\n")
		}
		generateExternalPromotedMethod(out, promotedMethod)
		existingRustMethodNames[promotedMethod.RustMethodName] = true
		*methodCount = *methodCount + 1
	}
}

func typeHasExplicitErrorStringMethod(typeMethods []*ast.FuncDecl) bool {
	for _, method := range typeMethods {
		if method.Name.Name != "Error" || method.Type.Results == nil || len(method.Type.Results.List) != 1 {
			continue
		}
		if resultType, ok := method.Type.Results.List[0].Type.(*ast.Ident); ok && resultType.Name == "string" {
			return true
		}
	}
	return false
}

func writeEmbeddedGoErrorMethod(out *strings.Builder) {
	out.WriteString("    pub fn error(&self) -> ")
	out.WriteString(GoTypeToRust(ast.NewIdent("string")))
	out.WriteString(" {\n")
	out.WriteString("        ")
	WriteWrapperPrefix(out)
	out.WriteString("format!(\"{}\", (*self.error")
	WriteBorrowMethod(out, false)
	out.WriteString(".as_ref().unwrap()))")
	WriteWrapperSuffix(out)
	out.WriteString("\n")
	out.WriteString("    }\n")
}

// generatePromotedMethod generates a forwarding method that delegates to an embedded type's method
func generatePromotedMethod(out *strings.Builder, method *ast.FuncDecl, ownerTypeName string, embeddedTypeName string) {
	generatePromotedMethodWithReason(out, method, ownerTypeName, embeddedTypeName, "")
}

// generatePromotedMethodWithReason is generatePromotedMethod, with an
// unimplemented! body giving unimplemented as its reason when that is set.
func generatePromotedMethodWithReason(out *strings.Builder, method *ast.FuncDecl, ownerTypeName string, embeddedTypeName string, unimplemented string) {
	mutableReceiver := methodRequiresMutableReceiver(method)
	params := promotedMethodParamBindings(method.Type.Params)
	goPtrResultInfos := goPtrResultInfosForFunc(method)
	goPtrResultSig, hasGoPtrResultSig := funcDeclSignatureFromTypeInfo(method)
	goPtrEmbeddedField := generatedGoPtrFieldForStructNameField(ownerTypeName, embeddedTypeName)

	out.WriteString("    pub fn ")
	out.WriteString(rustMethodName(method))
	out.WriteString("(")

	// Receiver
	if method.Recv != nil && len(method.Recv.List) > 0 {
		if mutableReceiver {
			out.WriteString("&mut self")
		} else {
			out.WriteString("&self")
		}

		// Add comma if there are more parameters
		if len(params) > 0 {
			out.WriteString(", ")
		}
	}

	// Other parameters
	for i, param := range params {
		if i > 0 {
			out.WriteString(", ")
		}
		out.WriteString(param.name)
		out.WriteString(": ")
		if elemRustType, ok := goPtrSlotParamDeclElemRustType(method, i); ok {
			out.WriteString(goPtrSlotParamRustType(elemRustType))
		} else if elemRustType, ok := goPtrParamDeclElemRustType(method, i); ok {
			out.WriteString("GoPtr<")
			out.WriteString(elemRustType)
			out.WriteString(">")
		} else {
			out.WriteString(GoTypeToRust(param.typ))
		}
	}

	out.WriteString(")")

	if len(goPtrResultInfos) > 0 && hasGoPtrResultSig {
		writeGoPtrFuncResultTypesFromInfos(out, goPtrResultSig, goPtrResultInfos)
	} else {
		writeFuncDeclResultTypes(out, method)
	}

	out.WriteString(" {\n")
	if unimplemented != "" {
		out.WriteString("        unimplemented!(")
		out.WriteString("\"" + unimplemented + "\"")
		out.WriteString(")\n")
		out.WriteString("    }\n")
		return
	}
	out.WriteString("        // Forward to embedded type's method\n")
	out.WriteString("        let embedded = self.")
	out.WriteString(ToSnakeCase(embeddedTypeName))
	out.WriteString(".clone();\n")
	if goPtrEmbeddedField {
		out.WriteString("        embedded.with_mut(|embedded_ref| { ")
		if !writePromotedGoPtrForwardedResult(out, goPtrResultSig, goPtrResultInfos, "", func() {
			writePromotedMethodForwardedCall(out, rustMethodName(method), params)
		}) {
			writePromotedMethodForwardedCall(out, rustMethodName(method), params)
		}
		out.WriteString(" })\n")
		out.WriteString("    }\n")
		return
	}
	if methodDeclTakesReceiverHandle(method) {
		// The embedded field's cell is the handle the method takes; the call
		// holds no borrow of it, which the method's own use would conflict
		// with.
		var hinted strings.Builder
		writeReceiverHandleHintedPointer(&hinted, "embedded", mutableReceiver)
		out.WriteString("        ")
		out.WriteString(strings.TrimRight(hinted.String(), " "))
		out.WriteString("\n")
		if mutableReceiver {
			out.WriteString("        let embedded_ref = unsafe { &mut *__recv_ptr };\n")
		} else {
			out.WriteString("        let embedded_ref = unsafe { &*__recv_ptr };\n")
		}
	} else {
		// The embedded struct is read under its lock, which is released
		// before the method runs, as a pointer method's call does: a method
		// that waits on a mutex another goroutine holds while that goroutine
		// reads the same struct would otherwise wait forever (#479, #315).
		NeedReceiverHandles()
		if mutableReceiver {
			out.WriteString("        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };\n")
		} else {
			out.WriteString("        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };\n")
		}
	}
	out.WriteString("        ")
	if !writePromotedGoPtrForwardedResult(out, goPtrResultSig, goPtrResultInfos, "", func() {
		writePromotedMethodForwardedCall(out, rustMethodName(method), params)
	}) {
		writePromotedMethodForwardedCall(out, rustMethodName(method), params)
	}
	out.WriteString("\n")
	out.WriteString("    }\n")
}

func writePromotedMethodForwardedCall(out *strings.Builder, methodName string, params []promotedMethodParamBinding) {
	out.WriteString("embedded_ref.")
	out.WriteString(methodName)
	out.WriteString("(")
	for i, param := range params {
		if i > 0 {
			out.WriteString(", ")
		}
		out.WriteString(param.name)
	}
	out.WriteString(")")
}

type promotedMethodParamBinding struct {
	name string
	typ  ast.Expr
}

func promotedMethodParamBindings(params *ast.FieldList) []promotedMethodParamBinding {
	if params == nil {
		return nil
	}
	var bindings []promotedMethodParamBinding
	paramIndex := 0
	for _, field := range params.List {
		if len(field.Names) == 0 {
			bindings = append(bindings, promotedMethodParamBinding{
				name: fmt.Sprintf("__arg%d", paramIndex),
				typ:  field.Type,
			})
			paramIndex++
			continue
		}
		for _, name := range field.Names {
			bindings = append(bindings, promotedMethodParamBinding{
				name: RustLocalIdent(name.Name),
				typ:  field.Type,
			})
			paramIndex++
		}
	}
	return bindings
}

func generateExternalPromotedMethod(out *strings.Builder, method externalPromotedMethod) {
	if method.Unimplemented != "" {
		if method.RWMutexAccessor {
			NeedGoRWMutex()
			out.WriteString("    pub fn " + rwMutexAccessorName + "(&self) -> GoRWMutex {\n")
		} else {
			out.WriteString("    pub fn " + method.RustMethodName + "(&self) {\n")
		}
		out.WriteString("        unimplemented!(\"" + method.Unimplemented + "\")\n")
		out.WriteString("    }\n")
		return
	}
	if method.RWMutexAccessor {
		NeedGoRWMutex()
		out.WriteString("    pub fn " + rwMutexAccessorName + "(&self) -> GoRWMutex {\n")
		if method.RawEmbeddedField {
			out.WriteString("        self." + method.EmbeddedFieldName + ".clone()\n")
		} else {
			// The guard of the embedded struct ends with the block; the
			// clone is the same lock.
			out.WriteString("        let embedded = self." + method.EmbeddedFieldName + ".clone();\n")
			out.WriteString("        let guard = embedded")
			WriteBorrowMethod(out, false)
			out.WriteString(";\n")
			out.WriteString("        guard.as_ref().unwrap()." + rwMutexAccessorName + "()\n")
		}
		out.WriteString("    }\n")
		return
	}
	if method.ThroughRWMutexAccessor {
		out.WriteString("    pub fn " + method.RustMethodName + "(&self) {\n")
		out.WriteString("        self." + rwMutexAccessorName + "()." + method.RustMethodName + "()\n")
		out.WriteString("    }\n")
		return
	}
	sig := method.Signature
	if sig == nil {
		return
	}
	params := sig.Params()
	results := sig.Results()
	goPtrResultInfos, _ := goPtrResultInfosForFuncObject(method.Func)

	out.WriteString("    pub fn ")
	out.WriteString(method.RustMethodName)
	if method.GenericArguments && params.Len() > 0 {
		out.WriteString("<")
		for i := 0; i < params.Len(); i++ {
			if i > 0 {
				out.WriteString(", ")
			}
			fmt.Fprintf(out, "T%d: 'static", i)
		}
		out.WriteString(">")
	}
	if method.RawEmbeddedField && method.MutableReceiver {
		out.WriteString("(&mut self")
	} else {
		out.WriteString("(&self")
	}
	for i := 0; i < params.Len(); i++ {
		if method.GenericArguments {
			fmt.Fprintf(out, ", _arg%d: T%d", i, i)
		} else {
			fmt.Fprintf(out, ", _arg%d: %s", i, goTypesParamTypeToRust(params.At(i).Type()))
		}
	}
	out.WriteString(")")
	if len(goPtrResultInfos) > 0 {
		writeGoPtrFuncResultTypesFromInfos(out, sig, goPtrResultInfos)
	} else if results.Len() > 0 {
		out.WriteString(" -> ")
		if results.Len() == 1 {
			out.WriteString(goTypesReturnTypeToRust(results.At(0).Type()))
		} else {
			out.WriteString("(")
			for i := 0; i < results.Len(); i++ {
				if i > 0 {
					out.WriteString(", ")
				}
				out.WriteString(goTypesReturnTypeToRust(results.At(i).Type()))
			}
			out.WriteString(")")
		}
	}
	out.WriteString(" {\n")
	if method.RawEmbeddedField {
		out.WriteString("        let embedded_ref = ")
		if method.MutableReceiver {
			out.WriteString("&mut self.")
		} else {
			out.WriteString("&self.")
		}
		out.WriteString(method.EmbeddedFieldName)
		out.WriteString(";\n")
	} else {
		out.WriteString("        let embedded = self.")
		out.WriteString(method.EmbeddedFieldName)
		out.WriteString(".clone();\n")
		if method.GoPtrEmbeddedField {
			out.WriteString("        embedded.with_mut(|embedded_ref| { ")
			inputHelperQualifier := goPtrHelperQualifierForFunc(method.Func)
			if !writePromotedGoPtrForwardedResult(out, sig, goPtrResultInfos, inputHelperQualifier, func() {
				writeExternalPromotedMethodForwardedCall(out, method.RustMethodName, params.Len())
			}) {
				writeExternalPromotedMethodForwardedCall(out, method.RustMethodName, params.Len())
			}
			out.WriteString(" })\n")
			out.WriteString("    }\n")
			return
		}
		if method.InterfaceField {
			// The interface value is copied out, so the lock is let go
			// before the method runs, and the copy can be borrowed mutably
			// for a trait method that takes &mut self (docs/core_model.md).
			out.WriteString("        let mut embedded_ref = { let __iface = (*embedded")
			WriteBorrowMethod(out, false)
			out.WriteString(").clone(); __iface.expect(\"runtime error: invalid memory address or nil pointer dereference\") };\n")
		} else {
			// The embedded struct is read under its lock, which is
			// released before the method runs, as the forwarder of a
			// method of this package's own embedded type does (#479,
			// #315).
			NeedReceiverHandles()
			if method.MutableReceiver {
				out.WriteString("        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };\n")
			} else {
				out.WriteString("        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };\n")
			}
		}
	}
	out.WriteString("        ")
	inputHelperQualifier := goPtrHelperQualifierForFunc(method.Func)
	if !writePromotedGoPtrForwardedResult(out, sig, goPtrResultInfos, inputHelperQualifier, func() {
		writeExternalPromotedMethodForwardedCall(out, method.RustMethodName, params.Len())
	}) {
		writeExternalPromotedMethodForwardedCall(out, method.RustMethodName, params.Len())
	}
	out.WriteString("\n")
	out.WriteString("    }\n")
}

func writeExternalPromotedMethodForwardedCall(out *strings.Builder, methodName string, paramCount int) {
	out.WriteString("embedded_ref.")
	out.WriteString(methodName)
	out.WriteString("(")
	for i := 0; i < paramCount; i++ {
		if i > 0 {
			out.WriteString(", ")
		}
		fmt.Fprintf(out, "_arg%d", i)
	}
	out.WriteString(")")
}

func writePromotedGoPtrForwardedResult(out *strings.Builder, sig *types.Signature, resultInfos map[int]goPtrResultInfo, inputHelperQualifier string, writeCall func()) bool {
	if len(resultInfos) == 0 || sig == nil || sig.Results() == nil || sig.Results().Len() == 0 {
		return false
	}
	results := sig.Results()
	if results.Len() == 1 {
		if _, ok := resultInfos[0]; !ok {
			return false
		}
		if inputHelperQualifier == "" {
			writeCall()
		} else {
			writeGoPtrConversion(out, inputHelperQualifier, "", writeCall)
		}
		return true
	}

	out.WriteString("{ let __result = ")
	writeCall()
	out.WriteString("; (")
	for i := 0; i < results.Len(); i++ {
		if i > 0 {
			out.WriteString(", ")
		}
		if _, ok := resultInfos[i]; ok && inputHelperQualifier != "" {
			index := i
			writeGoPtrConversion(out, inputHelperQualifier, "", func() {
				fmt.Fprintf(out, "__result.%d", index)
			})
		} else {
			fmt.Fprintf(out, "__result.%d", i)
		}
	}
	out.WriteString(") }")
	return true
}

func goPtrHelperQualifierForFunc(fn *types.Func) string {
	if fn == nil || fn.Pkg() == nil {
		return ""
	}
	return goPtrHelperQualifierForOwnerPackage(fn.Pkg().Path())
}

func shouldSplitGenericOwnMethodImpls(typeSpec *ast.TypeSpec, typeName string, typeMethods []*ast.FuncDecl, declaredTypeNames map[string]bool) bool {
	if typeSpec == nil || typeSpec.TypeParams == nil || len(typeSpec.TypeParams.List) == 0 || len(typeMethods) == 0 {
		return false
	}
	structDef, exists := structDefs[typeName]
	if !exists || !declaredTypeNames[typeName] {
		return true
	}
	if structDef.EmbedsError && !typeHasExplicitErrorStringMethod(typeMethods) {
		return false
	}
	return len(structDef.EmbeddedTypes) == 0
}

func writeGenericOwnMethodImpls(out *strings.Builder, rustTypeName string, typeSpec *ast.TypeSpec, typeMethods []*ast.FuncDecl, fileSet *token.FileSet, comments []*ast.CommentGroup) {
	type methodImplGroup struct {
		generics rustTypeGenerics
		methods  []*ast.FuncDecl
	}

	boundKinds := genericMethodBoundKinds(typeMethods)
	var groups []methodImplGroup
	for _, method := range typeMethods {
		generics := rustGenericMethodImplGenerics(typeSpec, boundKinds[method])
		if len(groups) == 0 || !sameRustTypeGenerics(groups[len(groups)-1].generics, generics) {
			groups = append(groups, methodImplGroup{generics: generics})
		}
		groups[len(groups)-1].methods = append(groups[len(groups)-1].methods, method)
	}

	for i, group := range groups {
		if i > 0 {
			out.WriteString("\n\n")
		}
		writeRustInherentImplHeader(out, group.generics, rustTypeName)
		for j, method := range group.methods {
			if j > 0 {
				out.WriteString("\n")
			}
			TranspileMethodImpl(out, method, fileSet, comments)
		}
		out.WriteString("}")
	}
}

type genericMethodBoundKind int

const (
	genericMethodBoundNone                  genericMethodBoundKind = 0
	genericMethodBoundGoValueClone          genericMethodBoundKind = 1 << 0
	genericMethodBoundRustClone             genericMethodBoundKind = 1 << 1
	genericMethodBoundGoTypeParamFieldClone genericMethodBoundKind = 1 << 2
)

func rustGenericMethodImplGenerics(typeSpec *ast.TypeSpec, boundKind genericMethodBoundKind) rustTypeGenerics {
	if boundKind&genericMethodBoundGoTypeParamFieldClone != 0 {
		if boundKind&genericMethodBoundRustClone != 0 && boundKind&genericMethodBoundGoValueClone != 0 {
			return rustTypeGenericsForTypeSpecWithParam(typeSpec, rustCloneGoValueCloneAndGoTypeParamFieldCloneTypeParam)
		}
		if boundKind&genericMethodBoundRustClone != 0 {
			return rustTypeGenericsForTypeSpecWithParam(typeSpec, rustCloneAndGoTypeParamFieldCloneTypeParam)
		}
		if boundKind&genericMethodBoundGoValueClone != 0 {
			return rustTypeGenericsForTypeSpecWithParam(typeSpec, rustGoValueCloneAndGoTypeParamFieldCloneTypeParam)
		}
		return rustTypeGenericsForTypeSpecWithParam(typeSpec, rustGoTypeParamFieldCloneTypeParam)
	}
	if boundKind&genericMethodBoundRustClone != 0 && boundKind&genericMethodBoundGoValueClone != 0 {
		return rustTypeGenericsForTypeSpecWithParam(typeSpec, rustCloneAndGoValueCloneTypeParam)
	}
	if boundKind&genericMethodBoundRustClone != 0 {
		return rustTypeGenericsForTypeSpec(typeSpec)
	}
	if boundKind&genericMethodBoundGoValueClone != 0 {
		return rustTypeGenericsForTypeSpecWithParam(typeSpec, rustGoValueCloneTypeParam)
	}
	return rustTypeGenericsForDeclarationTypeSpec(typeSpec)
}

func sameRustTypeGenerics(a rustTypeGenerics, b rustTypeGenerics) bool {
	return a.Decl == b.Decl && a.Use == b.Use && a.Where == b.Where
}

func genericMethodBoundKinds(typeMethods []*ast.FuncDecl) map[*ast.FuncDecl]genericMethodBoundKind {
	boundKinds := make(map[*ast.FuncDecl]genericMethodBoundKind)
	typeInfo := GetTypeInfo()
	methodByObject := make(map[types.Object]*ast.FuncDecl)
	methodByName := make(map[string]*ast.FuncDecl)
	if typeInfo != nil && typeInfo.info != nil {
		for _, method := range typeMethods {
			if method == nil || method.Name == nil {
				continue
			}
			methodByName[method.Name.Name] = method
			if obj := typeInfo.info.Defs[method.Name]; obj != nil {
				methodByObject[obj] = method
			}
		}
	}

	for _, method := range typeMethods {
		var boundKind genericMethodBoundKind
		if genericMethodUsesDirectTypeParamValue(method) {
			boundKind |= genericMethodBoundGoValueClone
		}
		if genericFunctionUsesNestedTypeParamFieldClone(method) {
			boundKind |= genericMethodBoundGoTypeParamFieldClone
		}
		boundKinds[method] = boundKind
	}
	if len(methodByObject) == 0 {
		return boundKinds
	}

	changed := true
	for changed {
		changed = false
		for _, method := range typeMethods {
			if genericMethodBoundIsComplete(boundKinds[method]) {
				continue
			}
			calledBound := methodCalledBoundKind(typeInfo, method, methodByObject, methodByName, boundKinds)
			if calledBound == genericMethodBoundNone {
				continue
			}
			nextBound := boundKinds[method] | calledBound
			if nextBound != boundKinds[method] {
				boundKinds[method] = nextBound
				changed = true
			}
		}
	}
	return boundKinds
}

func genericMethodUnionBoundKind(typeMethods []*ast.FuncDecl) genericMethodBoundKind {
	boundKinds := genericMethodBoundKinds(typeMethods)
	var union genericMethodBoundKind
	for _, boundKind := range boundKinds {
		union |= boundKind
	}
	return union
}

func collectPackageFunctions(files []*ast.File) []*ast.FuncDecl {
	var functions []*ast.FuncDecl
	for _, file := range files {
		if file == nil {
			continue
		}
		for _, decl := range file.Decls {
			fn, ok := decl.(*ast.FuncDecl)
			if !ok || fn.Recv != nil {
				continue
			}
			functions = append(functions, fn)
		}
	}
	return functions
}

func genericFunctionBoundKinds(functions []*ast.FuncDecl) map[*ast.FuncDecl]genericMethodBoundKind {
	boundKinds := make(map[*ast.FuncDecl]genericMethodBoundKind)
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.info == nil {
		return boundKinds
	}
	functionByObject := make(map[types.Object]*ast.FuncDecl)
	for _, fn := range functions {
		if fn == nil || fn.Name == nil {
			continue
		}
		if obj := typeInfo.info.Defs[fn.Name]; obj != nil {
			functionByObject[obj] = fn
		}
	}

	for _, fn := range functions {
		var boundKind genericMethodBoundKind
		if genericFunctionUsesDirectTypeParamValue(fn) {
			boundKind |= genericMethodBoundGoValueClone
		}
		if genericFunctionUsesNestedTypeParamFieldClone(fn) {
			boundKind |= genericMethodBoundGoTypeParamFieldClone
		}
		boundKinds[fn] = boundKind
	}
	if len(functionByObject) == 0 {
		return boundKinds
	}

	changed := true
	for changed {
		changed = false
		for _, fn := range functions {
			if genericMethodBoundIsComplete(boundKinds[fn]) {
				continue
			}
			calledBound := functionCalledBoundKind(typeInfo, fn, functionByObject, boundKinds)
			if calledBound == genericMethodBoundNone {
				continue
			}
			nextBound := boundKinds[fn] | calledBound
			if nextBound != boundKinds[fn] {
				boundKinds[fn] = nextBound
				changed = true
			}
		}
	}
	return boundKinds
}

func genericMethodBoundIsComplete(boundKind genericMethodBoundKind) bool {
	const all = genericMethodBoundGoValueClone | genericMethodBoundRustClone | genericMethodBoundGoTypeParamFieldClone
	return boundKind&all == all
}

func collectLocalInterfaceGoValueCloneTypes(files []*ast.File, boundKinds map[*ast.FuncDecl]genericMethodBoundKind) map[string]bool {
	interfaces := make(map[string]bool)
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.info == nil {
		return interfaces
	}
	functionByObject := make(map[*types.Func]*ast.FuncDecl)
	for _, fn := range collectPackageFunctions(files) {
		if fn == nil || fn.Name == nil {
			continue
		}
		obj, ok := typeInfo.info.Defs[fn.Name].(*types.Func)
		if !ok || obj == nil {
			continue
		}
		functionByObject[obj] = fn
	}
	for _, file := range files {
		ast.Inspect(file, func(node ast.Node) bool {
			call, ok := node.(*ast.CallExpr)
			if !ok {
				return true
			}
			fn, ok := callFunctionObjectFromTypeInfo(typeInfo, call)
			if !ok || fn == nil {
				return true
			}
			boundKind := genericMethodBoundNone
			if localFn := functionByObject[fn]; localFn != nil && boundKinds != nil {
				boundKind = boundKinds[localFn]
			} else if sourceInfo, ok := sourceFunctionDeclsByFunc[fn]; ok {
				boundKind = sourceInfo.boundKind
			}
			if boundKind&genericMethodBoundGoValueClone == 0 {
				return true
			}
			instance, ok := genericCallInstanceFromTypeInfo(typeInfo, call)
			if !ok {
				return true
			}
			for i := 0; i < instance.TypeArgs.Len(); i++ {
				ifaceName, ok := localNamedInterfaceTypeNameFromTypes(instance.TypeArgs.At(i))
				if !ok {
					continue
				}
				interfaces[RustTypeNameForUse(ifaceName)] = true
			}
			return true
		})
	}
	return interfaces
}

func collectLocalInterfaceGoComparableTypes(files []*ast.File) map[string]bool {
	interfaces := make(map[string]bool)
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.info == nil {
		return interfaces
	}
	for _, file := range files {
		ast.Inspect(file, func(node ast.Node) bool {
			call, ok := node.(*ast.CallExpr)
			if !ok {
				return true
			}
			fn, ok := callFunctionObjectFromTypeInfo(typeInfo, call)
			if !ok || fn == nil {
				return true
			}
			comparableIndexes := comparableTypeParamIndexes(fn)
			if len(comparableIndexes) == 0 {
				return true
			}
			instance, ok := genericCallInstanceFromTypeInfo(typeInfo, call)
			if !ok {
				return true
			}
			for _, index := range comparableIndexes {
				if index >= instance.TypeArgs.Len() {
					continue
				}
				ifaceName, ok := localNamedInterfaceTypeNameFromTypes(instance.TypeArgs.At(index))
				if !ok {
					continue
				}
				interfaces[RustTypeNameForUse(ifaceName)] = true
			}
			return true
		})
	}
	return interfaces
}

func markLocalInterfaceMapKeyType(interfaces map[string]bool, typ types.Type) {
	if interfaces == nil {
		return
	}
	if ifaceName, ok := localNamedInterfaceTypeNameFromTypes(typ); ok {
		interfaces[RustTypeNameForUse(ifaceName)] = true
	}
}

func collectLocalInterfaceMapKeyTypes(files []*ast.File) map[string]bool {
	interfaces := make(map[string]bool)
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.info == nil {
		return interfaces
	}
	for _, file := range files {
		ast.Inspect(file, func(node ast.Node) bool {
			mapType, ok := node.(*ast.MapType)
			if !ok {
				return true
			}
			markLocalInterfaceMapKeyType(interfaces, mapKeyTypeFromMapType(typeInfo, mapType))
			return true
		})
	}
	return interfaces
}

func comparableTypeParamIndexes(fn *types.Func) []int {
	if fn == nil {
		return nil
	}
	sig, ok := fn.Type().(*types.Signature)
	if !ok || sig.TypeParams() == nil {
		return nil
	}
	var indexes []int
	for i := 0; i < sig.TypeParams().Len(); i++ {
		if goTypeParamHasComparableConstraint(sig.TypeParams().At(i)) {
			indexes = append(indexes, i)
		}
	}
	return indexes
}

func genericCallInstanceFromTypeInfo(typeInfo *TypeInfo, call *ast.CallExpr) (types.Instance, bool) {
	if typeInfo == nil || typeInfo.info == nil || typeInfo.info.Instances == nil || call == nil {
		return types.Instance{}, false
	}
	ident := genericCallInstanceIdent(call.Fun)
	if ident == nil {
		return types.Instance{}, false
	}
	instance, ok := typeInfo.info.Instances[ident]
	if !ok || instance.TypeArgs == nil || instance.TypeArgs.Len() == 0 {
		return types.Instance{}, false
	}
	return instance, true
}

func genericCallInstanceIdent(fun ast.Expr) *ast.Ident {
	switch e := unwrapParens(fun).(type) {
	case *ast.Ident:
		return e
	case *ast.SelectorExpr:
		return e.Sel
	case *ast.IndexExpr:
		_, ident, ok := genericFunctionTargetFromBase(e.X)
		if ok {
			return ident
		}
	case *ast.IndexListExpr:
		_, ident, ok := genericFunctionTargetFromBase(e.X)
		if ok {
			return ident
		}
	}
	return nil
}

func functionCalledBoundKind(typeInfo *TypeInfo, fn *ast.FuncDecl, functionByObject map[types.Object]*ast.FuncDecl, boundKinds map[*ast.FuncDecl]genericMethodBoundKind) genericMethodBoundKind {
	if typeInfo == nil || typeInfo.info == nil || fn == nil || fn.Body == nil {
		return genericMethodBoundNone
	}
	calledBound := genericMethodBoundNone
	ast.Inspect(fn.Body, func(node ast.Node) bool {
		if genericMethodBoundIsComplete(calledBound) || node == nil {
			return false
		}
		call, ok := node.(*ast.CallExpr)
		if !ok {
			return true
		}
		targetObj, ok := callFunctionObjectFromTypeInfo(typeInfo, call)
		if !ok {
			return true
		}
		target := functionByObject[targetObj]
		if target == nil {
			return true
		}
		nextBound := calledBound | boundKinds[target]
		if nextBound != calledBound {
			calledBound = nextBound
			if genericMethodBoundIsComplete(calledBound) {
				return false
			}
		}
		return true
	})
	return calledBound
}

func methodCalledBoundKind(typeInfo *TypeInfo, method *ast.FuncDecl, methodByObject map[types.Object]*ast.FuncDecl, methodByName map[string]*ast.FuncDecl, boundKinds map[*ast.FuncDecl]genericMethodBoundKind) genericMethodBoundKind {
	if typeInfo == nil || typeInfo.info == nil || method == nil || method.Body == nil {
		return genericMethodBoundNone
	}
	calledBound := genericMethodBoundNone
	ast.Inspect(method.Body, func(node ast.Node) bool {
		if genericMethodBoundIsComplete(calledBound) || node == nil {
			return false
		}
		call, ok := node.(*ast.CallExpr)
		if !ok {
			return true
		}
		sel, ok := unwrapParens(call.Fun).(*ast.SelectorExpr)
		if !ok {
			return true
		}
		selection := typeInfo.info.Selections[sel]
		if selection == nil || selection.Obj() == nil {
			return true
		}
		target := methodByObject[selection.Obj()]
		if target == nil {
			target = methodByName[selection.Obj().Name()]
		}
		if target != nil {
			nextBound := calledBound | boundKinds[target]
			if nextBound != calledBound {
				calledBound = nextBound
				if genericMethodBoundIsComplete(calledBound) {
					return false
				}
			}
		}
		return true
	})
	return calledBound
}

func genericMethodUsesDirectTypeParamValue(method *ast.FuncDecl) bool {
	typeInfo := GetTypeInfo()
	if typeInfo == nil || method == nil || method.Type == nil {
		return false
	}
	if fieldListHasDirectTypeParam(typeInfo, method.Type.Params) || fieldListHasDirectTypeParam(typeInfo, method.Type.Results) {
		return true
	}
	return methodBodyUsesDirectTypeParamValue(typeInfo, method.Body)
}

func genericFunctionUsesNestedTypeParamFieldClone(fn *ast.FuncDecl) bool {
	typeInfo := GetTypeInfo()
	if typeInfo == nil || fn == nil || fn.Type == nil {
		return false
	}
	// A value receiver is copied before the method body runs. When that
	// receiver is a generic struct whose value contains a type parameter, the
	// implicit self.__go_value_clone() needs the same bound as an explicit
	// assignment of the receiver value. Pointer receivers only clone their
	// handle and do not need the stronger bound.
	if fn.Recv != nil {
		for _, field := range fn.Recv.List {
			receiverType := field.Type
			for {
				paren, ok := receiverType.(*ast.ParenExpr)
				if !ok {
					break
				}
				receiverType = paren.X
			}
			if _, pointerReceiver := receiverType.(*ast.StarExpr); !pointerReceiver && exprUsesNestedTypeParamFieldClone(typeInfo, receiverType) {
				return true
			}
		}
	}
	if fieldListUsesNestedTypeParamFieldClone(typeInfo, fn.Type.Params) || fieldListUsesNestedTypeParamFieldClone(typeInfo, fn.Type.Results) {
		return true
	}
	if fn.Body == nil {
		return false
	}
	usesBound := false
	ast.Inspect(fn.Body, func(node ast.Node) bool {
		if usesBound || node == nil {
			return false
		}
		check := func(exprs []ast.Expr) {
			for _, expr := range exprs {
				if exprUsesNestedTypeParamFieldClone(typeInfo, expr) {
					usesBound = true
					return
				}
			}
		}
		switch n := node.(type) {
		case *ast.ReturnStmt:
			check(n.Results)
		case *ast.AssignStmt:
			check(n.Rhs)
		case *ast.ValueSpec:
			check(n.Values)
		case *ast.CallExpr:
			check(n.Args)
		}
		return !usesBound
	})
	return usesBound
}

func fieldListUsesNestedTypeParamFieldClone(typeInfo *TypeInfo, fields *ast.FieldList) bool {
	if fields == nil {
		return false
	}
	for _, field := range fields.List {
		if field != nil && exprUsesNestedTypeParamFieldClone(typeInfo, field.Type) {
			return true
		}
	}
	return false
}

func exprUsesNestedTypeParamFieldClone(typeInfo *TypeInfo, expr ast.Expr) bool {
	if typeInfo == nil || expr == nil {
		return false
	}
	typ := typeInfo.GetType(expr)
	if typ == nil {
		return false
	}
	if _, direct := types.Unalias(typ).(*types.TypeParam); direct {
		return false
	}
	params := make(map[string]bool)
	collectGoTypeParamFieldCloneParams(typ, params, make(map[types.Type]bool))
	return len(params) > 0
}

func genericSignatureUsesGoPtrDirectTypeParam(fn *ast.FuncDecl) bool {
	if fn == nil {
		return false
	}
	fnObj, hasFnObj := sliceElemPtrReturnFuncObject(fn)
	sig, ok := funcDeclSignatureFromTypeInfo(fn)
	if !ok {
		return false
	}
	if params := sig.Params(); params != nil {
		for i := 0; i < params.Len(); i++ {
			if hasFnObj {
				if info, ok := goPtrParamResultInfoForFunc(fnObj, i); ok && goPtrInfoElemIsDirectTypeParam(info) {
					return true
				}
			}
			if _, ok := goPtrParamInfoForDeclObject(fn, i); ok && pointerElemIsDirectTypeParam(params.At(i).Type()) {
				return true
			}
		}
	}
	if results := sig.Results(); results != nil {
		resultInfos := goPtrResultInfosForFunc(fn)
		for i := 0; i < results.Len(); i++ {
			if _, ok := resultInfos[i]; ok && pointerElemIsDirectTypeParam(results.At(i).Type()) {
				return true
			}
		}
	}
	return false
}

func goPtrInfoElemIsDirectTypeParam(info goPtrResultInfo) bool {
	if info.elemType == nil {
		return false
	}
	_, ok := types.Unalias(info.elemType).(*types.TypeParam)
	return ok
}

func pointerElemIsDirectTypeParam(typ types.Type) bool {
	ptr, ok := types.Unalias(typ).Underlying().(*types.Pointer)
	if !ok {
		return false
	}
	_, ok = types.Unalias(ptr.Elem()).(*types.TypeParam)
	return ok
}

func fieldListHasDirectTypeParam(typeInfo *TypeInfo, fields *ast.FieldList) bool {
	if fields == nil {
		return false
	}
	for _, field := range fields.List {
		if field == nil || field.Type == nil {
			continue
		}
		if exprHasDirectTypeParam(typeInfo, field.Type) {
			return true
		}
	}
	return false
}

func methodBodyUsesDirectTypeParamValue(typeInfo *TypeInfo, body *ast.BlockStmt) bool {
	if body == nil {
		return false
	}
	usesTypeParam := false
	ast.Inspect(body, func(node ast.Node) bool {
		if usesTypeParam || node == nil {
			return false
		}
		switch stmt := node.(type) {
		case *ast.ReturnStmt:
			for _, result := range stmt.Results {
				if exprHasDirectTypeParam(typeInfo, result) {
					usesTypeParam = true
					return false
				}
			}
		case *ast.AssignStmt:
			for _, rhs := range stmt.Rhs {
				if exprHasDirectTypeParam(typeInfo, rhs) {
					usesTypeParam = true
					return false
				}
			}
		case *ast.ValueSpec:
			for _, value := range stmt.Values {
				if exprHasDirectTypeParam(typeInfo, value) {
					usesTypeParam = true
					return false
				}
			}
		case *ast.CallExpr:
			for _, arg := range stmt.Args {
				if exprHasDirectTypeParam(typeInfo, arg) {
					usesTypeParam = true
					return false
				}
			}
		}
		return true
	})
	return usesTypeParam
}

func exprHasDirectTypeParam(typeInfo *TypeInfo, expr ast.Expr) bool {
	if typeInfo == nil || expr == nil {
		return false
	}
	typ := typeInfo.GetType(expr)
	if typ == nil {
		return false
	}
	_, ok := types.Unalias(typ).(*types.TypeParam)
	return ok
}

// getReceiverType extracts the type name from a receiver type expression
func getReceiverType(expr ast.Expr) string {
	switch t := expr.(type) {
	case *ast.Ident:
		return t.Name
	case *ast.StarExpr:
		return getReceiverType(t.X)
	case *ast.IndexExpr:
		return getReceiverType(t.X)
	case *ast.IndexListExpr:
		return getReceiverType(t.X)
	}
	return "Unknown"
}

// implementsInterface checks if a type implements all methods of an interface
func implementsInterface(typeMethods []*ast.FuncDecl, iface *ast.InterfaceType) bool {
	// Check each interface method
	for _, method := range iface.Methods.List {
		if len(method.Names) == 0 {
			continue
		}
		methodName := method.Names[0].Name

		// Check if the type has this method
		found := false
		for _, typeMethod := range typeMethods {
			if typeMethod.Name.Name == methodName {
				found = true
				break
			}
		}

		if !found {
			return false
		}
	}

	return true
}

func Transpile(file *ast.File, fileSet *token.FileSet, typeInfo *TypeInfo) (string, *ImportTracker, map[string]bool) {
	return TranspileWithMapping(file, fileSet, typeInfo, nil)
}

// TranspileSource parses a raw Go source string and returns the transpiled
// Rust as a string. The source must be a complete Go file (with a `package`
// clause). External (non-stdlib) imports are not resolved in this mode —
// for projects with dependencies, use the file-based pipeline instead.
func TranspileSource(source string) (string, error) {
	fileSet := token.NewFileSet()
	file, err := parser.ParseFile(fileSet, "input.go", source, parser.ParseComments|parser.SkipObjectResolution)
	if err != nil {
		return "", fmt.Errorf("parse error: %v", err)
	}

	typeInfo, err := NewTypeInfo([]*ast.File{file}, fileSet)
	if err != nil {
		return "", fmt.Errorf("type check error: %v", err)
	}
	normalizeProgramSyntax(typeInfo.info, []*ast.File{file})

	cd := NewConcurrencyDetector()
	cd.AnalyzeProject([]*ast.File{file})
	SetConcurrencyDetector(cd)
	defer SetConcurrencyDetector(nil)

	rust, _, _ := Transpile(file, fileSet, typeInfo)
	return rust, nil
}

func TranspileWithMapping(file *ast.File, fileSet *token.FileSet, typeInfo *TypeInfo, packageMapping map[string]string) (string, *ImportTracker, map[string]bool) {
	// Each file numbers its receive temporaries from 1, so a file's Rust
	// does not depend on the files written before it.
	receiveAssignmentTempCount = 0
	stripCallSelectorParens(file)
	if typeInfo != nil {
		scopeLocalTypeDeclarations(typeInfo.info, []*ast.File{file})
	}
	// Each file numbers its operand temporaries from 1, so a file's Rust
	// does not depend on the files written before it.
	binaryRightOperandTempCount = 0
	// Each file numbers its print operand temporaries from 1, so a file's
	// Rust does not depend on the files written before it.
	fmtOperandTempCount = 0
	// And the arguments a defer or go statement evaluates.
	statementCallArgumentCount = 0
	valueMethodReceivers = map[*ast.SelectorExpr]*ast.SelectorExpr{}
	valueMethodReceiverDerefs = map[ast.Expr]bool{}
	gotoLoopLabelCount = 0
	gotoSyntheticNames = collectGotoSyntheticNameConflicts(file)
	gotoReenterFlagNames, gotoReenterFlagTaken = nil, nil
	// Create trackers
	imports := NewImportTracker()
	helpers := &HelperTracker{}
	parentCtx := GetTranspileContext()
	if parentCtx == nil && typeInfo != nil && typeInfo.pkg != nil {
		resetPackageMethodReceiverMutability()
		registerPackageMethodReceiverMutability(typeInfo.pkg.Path(), []*ast.File{file})
		registerInterfaceMethodMutableReceivers([]*types.Package{typeInfo.pkg})
		registerPackageTypeDefinitionTypeExprs([]*ast.File{file}, typeInfo)
	}
	session := NewTranspileSession(typeInfo, packageMapping)
	packageState := NewPackageState()
	// A file transpiled with no package of its own, as TranspileSource does,
	// has no package-wide analysis to read.
	standalonePackageState := parentCtx == nil || parentCtx.Package == nil
	if parentCtx != nil {
		if parentCtx.Session != nil {
			session = parentCtx.Session
		}
		if parentCtx.Package != nil {
			packageState = parentCtx.Package
		}
	}
	packageState.JsonDecodeSupportNeeded = packageState.JsonDecodeSupportNeeded ||
		packageNeedsJsonDecodeSupport([]*ast.File{file}, typeInfo)
	fileState := NewFileState(imports, helpers, NewStatementPreprocessor(fileSet))
	fileExternalPackages := make(map[string]bool)
	for _, imp := range file.Imports {
		path := strings.Trim(imp.Path.Value, `"`)
		if !isStdlibPackage(path) {
			fileExternalPackages[path] = true
		}
	}

	// Initialize variable tracking table
	vt := NewVarTable()
	SetVarTable(vt)
	defer SetVarTable(nil)

	// Set up a child context that shares session/package state but owns fresh file state.
	ctx := &TranspileContext{
		Session:        session,
		Package:        packageState,
		File:           fileState,
		Imports:        imports,
		Helpers:        helpers,
		PackageMapping: packageMapping,
	}
	if parentCtx != nil {
		ctx.UsePackageExternalStubs = parentCtx.UsePackageExternalStubs
		ctx.UsePackageHelpers = parentCtx.UsePackageHelpers
		ctx.DeferErrorSentinelRegistry = parentCtx.DeferErrorSentinelRegistry
		ctx.CurrentModuleName = parentCtx.CurrentModuleName
	}
	SetTranspileContext(ctx)
	defer SetTranspileContext(parentCtx)
	// A file transpiled on its own records its type names in its own
	// session; a package's files were recorded before they were written.
	if parentCtx == nil && typeInfo != nil {
		recordHelperBindingTypeRenames(ctx.Session.HelperBindingTypeRenames, []*ast.File{file}, typeInfo.info)
	}
	reserveSiblingRustTypeNames(imports)
	preexistingAnonymousStructs := snapshotAnonymousStructNames()
	preexistingAnonymousStructAliases := snapshotAnonymousStructAliasNames()
	if currentContext != nil && currentContext.Package != nil && len(currentContext.Package.MethodNameOverrides) == 0 {
		currentContext.Package.MethodNameOverrides = assignPackageMethodNames([]*ast.File{file}, typeInfo)
		packageMethodNameOverrides = currentContext.Package.MethodNameOverrides
	}
	if currentContext != nil && currentContext.Package != nil && len(currentContext.Package.ConstantNameOverrides) == 0 {
		currentContext.Package.ConstantNameOverrides = assignPackageConstantNames([]*ast.File{file})
	}
	if currentContext != nil && currentContext.Package != nil && len(currentContext.Package.MethodsByType) == 0 {
		currentContext.Package.MethodsByType = collectPackageMethods([]*ast.File{file})
	}
	if currentContext != nil && currentContext.Package != nil && len(currentContext.Package.LocalInterfaceGoComparable) == 0 {
		currentContext.Package.LocalInterfaceGoComparable = collectLocalInterfaceGoComparableTypes([]*ast.File{file})
	}
	if currentContext != nil && currentContext.Package != nil && len(currentContext.Package.LocalInterfaceMapKeyTypes) == 0 {
		currentContext.Package.LocalInterfaceMapKeyTypes = collectLocalInterfaceMapKeyTypes([]*ast.File{file})
	}

	// Transpile the body
	var body strings.Builder
	fileAnalysis := analyzeTranspileFile(file, typeInfo)
	// Its own map keys are then the package's, which structNeedsOrd reads.
	if standalonePackageState {
		for name := range fileAnalysis.mapKeyStructTypes {
			packageState.MapKeyStructTypes[name] = true
		}
	}
	registerMapKeyAnonymousStructs(file)
	packageGlobalNames = make(map[string]bool)
	if currentContext != nil && currentContext.Package != nil {
		if currentContext.Package.PackageGlobalGoPtrElemRust == nil {
			currentContext.Package.PackageGlobalGoPtrElemRust = make(map[string]string)
		}
		packageGlobalGoPtrElemRust = currentContext.Package.PackageGlobalGoPtrElemRust
	} else {
		packageGlobalGoPtrElemRust = make(map[string]string)
	}
	prevComparableStructTypes := comparableStructTypes
	prevComparedAnonymousStructs := comparedAnonymousStructs
	comparedAnonymousStructs = fileAnalysis.comparedAnonymousStructs
	prevLocalInterfaceEqualityTypes := localInterfaceEqualityTypes
	prevAnonymousInterfaceAssertionTraits := anonymousInterfaceAssertionTraits
	comparableStructTypes = make(map[string]bool)
	for name := range fileAnalysis.comparableStructTypes {
		comparableStructTypes[name] = true
	}
	// == on errors and errors.Is compare an error struct whose value is
	// the error by its value (#510).
	markValueComparedErrorStructs(comparableStructTypes)
	if currentContext != nil && currentContext.Package != nil {
		for name := range currentContext.Package.ComparableStructTypes {
			comparableStructTypes[name] = true
		}
		for name := range currentContext.Package.MapKeyStructTypes {
			comparableStructTypes[name] = true
		}
		for name := range fileAnalysis.pointerComparablePointees {
			currentContext.Package.PointerComparablePointeeTypes[name] = true
		}
		for name := range fileAnalysis.localInterfaceMapKeyTypes {
			currentContext.Package.LocalInterfaceMapKeyTypes[name] = true
		}
	}
	localInterfaceEqualityTypes = withAssignableLocalInterfaces(fileAnalysis.localInterfaceEqualityTypes)
	anonymousInterfaceAssertionTraits = make(map[string]anonymousInterfaceAssertionTrait)
	defer func() {
		comparableStructTypes = prevComparableStructTypes
		comparedAnonymousStructs = prevComparedAnonymousStructs
		localInterfaceEqualityTypes = prevLocalInterfaceEqualityTypes
		anonymousInterfaceAssertionTraits = prevAnonymousInterfaceAssertionTraits
	}()

	// Collect methods by receiver type
	methods := make(map[string][]*ast.FuncDecl)
	typePositions := make(map[string]token.Pos)
	interfaces := make(map[string]*ast.InterfaceType)
	var functions []*ast.FuncDecl
	var types []struct {
		spec *ast.TypeSpec
		decl *ast.GenDecl
	}
	typeIndexByName := make(map[string]int)
	var consts []*ast.GenDecl
	var globalVars []*ast.GenDecl

	for _, importSpec := range file.Imports {
		if importSpec == nil || importSpec.Path == nil {
			continue
		}
		path := strings.Trim(importSpec.Path.Value, `"`)
		trackGoImport(path, importSpec.Name)
	}

	// First pass: categorize declarations
	for _, decl := range file.Decls {
		switch d := decl.(type) {
		case *ast.FuncDecl:
			if d.Name.Name == "_" {
				// A function or method named _ can never be called, and
				// a type may declare any number of them: none is written.
				continue
			}
			if d.Recv != nil && len(d.Recv.List) > 0 {
				// This is a method
				methodName := d.Name.Name
				recvType := getReceiverType(d.Recv.List[0].Type)
				if _, exists := typePositions[recvType]; !exists {
					typePositions[recvType] = d.Pos()
				}
				methods[recvType] = append(methods[recvType], d)
				// Track types with Error() string method (error interface)
				if methodName == "Error" {
					if d.Type.Results != nil && len(d.Type.Results.List) == 1 {
						if resultType, ok := d.Type.Results.List[0].Type.(*ast.Ident); ok && resultType.Name == "string" {
							RegisterErrorImplType(recvType)
						}
					}
				}
				if methodName == "String" {
					if (d.Type.Params == nil || len(d.Type.Params.List) == 0) && d.Type.Results != nil && len(d.Type.Results.List) == 1 {
						if resultType, ok := d.Type.Results.List[0].Type.(*ast.Ident); ok && resultType.Name == "string" {
							RegisterStringerImplType(recvType)
						}
					}
				}
			} else {
				// Regular function
				functions = append(functions, d)
				if d.Name.Name == "init" {
					hasInitFunction = true
				}
			}
		case *ast.GenDecl:
			switch d.Tok {
			case token.IMPORT:
				// Track imports for external package handling
				for _, spec := range d.Specs {
					if importSpec, ok := spec.(*ast.ImportSpec); ok {
						path := strings.Trim(importSpec.Path.Value, `"`)
						// Track this import (will be handled based on external package mode)
						trackGoImport(path, importSpec.Name)
					}
				}
			case token.TYPE:
				for _, spec := range d.Specs {
					if typeSpec, ok := spec.(*ast.TypeSpec); ok {
						typeEntry := struct {
							spec *ast.TypeSpec
							decl *ast.GenDecl
						}{typeSpec, d}
						if existingIndex, exists := typeIndexByName[typeSpec.Name.Name]; exists {
							if typeSpecCompletenessScore(typeSpec) > typeSpecCompletenessScore(types[existingIndex].spec) {
								types[existingIndex] = typeEntry
							}
							continue
						}
						typeIndexByName[typeSpec.Name.Name] = len(types)
						types = append(types, typeEntry)
						if typeSpec.Assign != 0 {
							RegisterTypeAlias(typeSpec.Name.Name)
							if _, isFuncType := typeSpec.Type.(*ast.FuncType); isFuncType {
								RegisterFunctionTypeAlias(typeSpec.Name.Name)
							}
						} else if _, isFuncType := typeSpec.Type.(*ast.FuncType); isFuncType {
							RegisterTypeAlias(typeSpec.Name.Name)
							RegisterFunctionTypeAlias(typeSpec.Name.Name)
						} else {
							_, isStruct := typeSpec.Type.(*ast.StructType)
							_, isInterface := typeSpec.Type.(*ast.InterfaceType)
							if !isStruct && !isInterface {
								registerTypeDefinitionForTypeExpr(typeSpec.Name.Name, typeSpec.Type)
							}
						}
						// Track interfaces
						if ifaceType, ok := typeSpec.Type.(*ast.InterfaceType); ok && !isEmptyInterfaceExpr(ifaceType) {
							interfaces[typeSpec.Name.Name] = ifaceType
							RegisterInterfaceType(typeSpec.Name.Name)
						}
					}
				}
			case token.CONST:
				consts = append(consts, d)
			case token.VAR:
				globalVars = append(globalVars, d)
			}
		}
	}
	if len(globalVars) > 0 {
		hasInitFunction = true
	}
	reserveFileRustTypeNames(imports, types)
	registerPackageGlobalNames(globalVars)
	nilPointerReceiverMethodHelpers := collectNilPointerReceiverMethodHelpers(file, typeInfo, methods)
	restoreNilPointerReceiverMethodHelpers := setCurrentNilPointerReceiverMethodHelpers(nilPointerReceiverMethodHelpers)
	defer restoreNilPointerReceiverMethodHelpers()
	localFunctionInterfaces := fileAnalysis.functionLocalInterfaces
	for name, ifaceType := range localFunctionInterfaces {
		if isEmptyInterfaceExpr(ifaceType) {
			continue
		}
		interfaces[name] = ifaceType
		localInterfaces[name] = true
		RegisterInterfaceType(name)
	}
	hasGlobals := hasNamedPackageGlobals(globalVars)
	for _, fn := range functions {
		registerFunctionSignatureDecl(fn)
	}
	registerSliceElemPtrFactsFromFiles([]*ast.File{file})
	if currentContext != nil && currentContext.Package != nil && len(currentContext.Package.FunctionBoundKinds) == 0 {
		currentContext.Package.FunctionBoundKinds = genericFunctionBoundKinds(collectPackageFunctions([]*ast.File{file}))
	}
	if currentContext != nil && currentContext.Package != nil && len(currentContext.Package.LocalInterfaceGoValueClone) == 0 {
		currentContext.Package.LocalInterfaceGoValueClone = collectLocalInterfaceGoValueCloneTypes([]*ast.File{file}, currentContext.Package.FunctionBoundKinds)
	}
	functionNames := assignFunctionNames(functions)
	if parentCtx == nil && currentContext != nil && currentContext.Package != nil {
		functionOverrideNames := currentContext.Package.FunctionNameOverrides
		if len(functionNames) > 0 {
			functionOverrideNames = make(map[string]string, len(currentContext.Package.FunctionNameOverrides)+len(functionNames))
			for goName, rustName := range currentContext.Package.FunctionNameOverrides {
				functionOverrideNames[goName] = rustName
			}
			for fn, rustName := range functionNames {
				if fn.Name.Name != "init" {
					functionOverrideNames[fn.Name.Name] = rustName
				}
			}
		}
		currentContext.Package.GlobalNameOverrides = assignPackageGlobalNameOverrides([]*ast.File{file}, functionOverrideNames)
		packageGlobalNameOverrides = currentContext.Package.GlobalNameOverrides
	}
	SetFunctionNameOverrides(functionNames)
	defer SetFunctionNameOverrides(nil)

	// Track if we need spacing between declarations
	first := true

	// Output constants first
	for _, c := range consts {
		if !first {
			body.WriteString("\n\n")
		}
		first = false
		TranspileConstDecl(&body, c)
	}

	var localInterfaceNames []string
	for name := range localFunctionInterfaces {
		localInterfaceNames = append(localInterfaceNames, name)
	}
	slices.Sort(localInterfaceNames)
	for _, name := range localInterfaceNames {
		if !first {
			body.WriteString("\n\n")
		}
		first = false
		TranspileTypeDecl(&body, &ast.TypeSpec{
			Name: ast.NewIdent(name),
			Type: localFunctionInterfaces[name],
		}, nil)
	}

	// Output type declarations
	for _, t := range types {
		if structType, ok := t.spec.Type.(*ast.StructType); ok {
			registerStructTypeSpecDef(t.spec, structType)
		}
	}
	markComparableInterfaceImplementorStructs(types, methods, interfaces)
	importedInterfaceImpls := fileAnalysis.importedInterfaceImpls
	if ctx := GetTranspileContext(); ctx != nil && ctx.Package != nil && len(ctx.Package.ImportedInterfaceImpls) > 0 {
		importedInterfaceImpls = ctx.Package.ImportedInterfaceImpls
	}
	importedPointerInterfaceImpls := fileAnalysis.importedPointerInterfaceImpls
	if ctx := GetTranspileContext(); ctx != nil && ctx.Package != nil && len(ctx.Package.ImportedPointerInterfaceImpls) > 0 {
		importedPointerInterfaceImpls = ctx.Package.ImportedPointerInterfaceImpls
	}
	externalLocalInterfaceImpls := fileAnalysis.externalLocalInterfaceImpls(interfaces)
	if ctx := GetTranspileContext(); ctx != nil && ctx.Package != nil && len(ctx.Package.ExternalLocalInterfaceImpls) > 0 {
		externalLocalInterfaceImpls = filterExternalLocalInterfaceImplsForInterfaces(externalLocalInterfaceImpls, interfaces)
		externalLocalInterfaceImpls = mergeExternalLocalInterfaceImpls(
			externalLocalInterfaceImpls,
			filterExternalLocalInterfaceImplsForInterfaces(ctx.Package.ExternalLocalInterfaceImpls, interfaces),
		)
	}
	// DCE: when a stdlib package is transpiled from source, types unreachable
	// from live code are pruned. prunedTypeNames gates the type decl, its impl
	// block, and any `impl LocalIface for T` so nothing references a dropped type.
	prunedTypeNames := map[string]bool{}
	for _, t := range types {
		if isPrunedSourceDecl(t.spec.Name) {
			prunedTypeNames[t.spec.Name.Name] = true
		}
	}
	for _, t := range types {
		if prunedTypeNames[t.spec.Name.Name] {
			continue
		}
		if !first {
			body.WriteString("\n\n")
		}
		first = false
		// Output doc comments if present
		outputComment(&body, t.decl.Doc, "", true)
		TranspileTypeDecl(&body, t.spec, t.decl)
	}

	emittedAnonymousStructs := make(map[string]bool)
	writeAnonymousStructDefinitions(&body, &first, emittedAnonymousStructs, preexistingAnonymousStructs, preexistingAnonymousStructAliases)

	if hasGlobals {
		if !first {
			body.WriteString("\n\n")
		}
		first = false
		TranspilePackageGlobals(&body, globalVars)
	}

	// Output impl blocks for types with methods in source file order
	// Also include types that have embedded types (for method promotion)
	var typeNames []string
	typesWithImpls := make(map[string]bool)
	declaredTypeNames := make(map[string]bool)
	typeSpecByName := make(map[string]*ast.TypeSpec)
	for _, t := range types {
		declaredTypeNames[t.spec.Name.Name] = true
		typeSpecByName[t.spec.Name.Name] = t.spec
	}

	// Add types that have methods
	for typeName := range methods {
		typeNames = append(typeNames, typeName)
		typesWithImpls[typeName] = true
	}

	// Add types that have embedded types (even if they don't have their own methods)
	for typeName, structDef := range structDefs {
		if declaredTypeNames[typeName] && len(structDef.EmbeddedTypes) > 0 && !typesWithImpls[typeName] {
			typeNames = append(typeNames, typeName)
			typesWithImpls[typeName] = true
		}
	}

	for typeName := range importedInterfaceImpls {
		// An interface that embeds io.Writer implements it, but its values
		// are boxes, whose impls writeEmbeddedTraitObjectAdapters writes:
		// the trait itself is no type to implement anything for.
		if _, iface := localInterfaceNamedTypeByName(typeName); iface != nil {
			continue
		}
		if declaredTypeNames[typeName] && !typesWithImpls[typeName] {
			typeNames = append(typeNames, typeName)
			typesWithImpls[typeName] = true
		}
	}

	ifaceNamesForDeclaredTypes := packageLocalInterfaceNames(interfaces)
	for _, t := range types {
		typeName := t.spec.Name.Name
		if typesWithImpls[typeName] {
			continue
		}
		if _, iface := localInterfaceNamedTypeByName(typeName); iface != nil {
			continue
		}
		for _, ifaceName := range ifaceNamesForDeclaredTypes {
			if prunedTypeNames[ifaceName] || localInterfaceTypeIsPruned(ifaceName) {
				continue
			}
			if currentPackageTypeImplementsInterface(typeName, localInterfaceTypesByName(ifaceName)) {
				typeNames = append(typeNames, typeName)
				typesWithImpls[typeName] = true
				break
			}
		}
	}

	packageMethods := methods
	if currentContext != nil && currentContext.Package != nil && len(currentContext.Package.MethodsByType) > 0 {
		packageMethods = currentContext.Package.MethodsByType
	}

	sort.Slice(typeNames, func(i, j int) bool {
		pos1, exists1 := typePositions[typeNames[i]]
		pos2, exists2 := typePositions[typeNames[j]]
		// If one doesn't have a position, put it at the end
		if !exists1 && !exists2 {
			return typeNames[i] < typeNames[j] // Alphabetical order
		}
		if !exists1 {
			return false
		}
		if !exists2 {
			return true
		}
		// The instantiations of one generic type share its position.
		if pos1 != pos2 {
			return pos1 < pos2
		}
		return typeNames[i] < typeNames[j]
	})

	for _, typeName := range typeNames {
		if prunedTypeNames[typeName] {
			continue
		}
		if typeAliasSkipsLocalImpl(typeName) {
			continue
		}
		typeMethods := methods[typeName] // May be nil if type has no methods
		if typeMethods == nil {
			typeMethods = []*ast.FuncDecl{}
		}
		// Cross-file DCE: prunedTypeNames only covers types declared in this
		// file. When the type decl was pruned in another file, skip its impl
		// block here too so it doesn't reference a type that was never emitted.
		if implReceiverTypeIsPruned(typeMethods) {
			continue
		}
		previousTypeMethods := currentTypeMethods
		currentTypeMethods = typeMethods
		rustTypeName := rustImplTypeNameForUse(typeName)
		if !first {
			body.WriteString("\n\n")
		}
		first = false
		if IsFunctionTypeAlias(typeName) {
			writeFunctionTypeAliasMethodImpl(&body, rustTypeName, typeMethods, fileSet, file.Comments)
			writeFunctionTypeImportedInterfaceImpls(&body, rustTypeName, importedInterfaceImpls[typeName])
			currentTypeMethods = previousTypeMethods
			continue
		}
		typeSpec := typeSpecByName[typeName]
		if shouldSplitGenericOwnMethodImpls(typeSpec, typeName, typeMethods, declaredTypeNames) {
			writeGenericOwnMethodImpls(&body, rustTypeName, typeSpec, typeMethods, fileSet, file.Comments)
		} else {
			generics := rustGenericMethodImplGenerics(typeSpec, genericMethodUnionBoundKind(typeMethods))
			body.WriteString("impl")
			body.WriteString(generics.Decl)
			body.WriteString(" ")
			body.WriteString(rustTypeName)
			body.WriteString(generics.Use)
			body.WriteString(" {\n")

			// First, output the type's own methods
			methodCount := 0
			for _, method := range typeMethods {
				if methodCount > 0 {
					body.WriteString("\n")
				}
				TranspileMethodImpl(&body, method, fileSet, file.Comments)
				methodCount++
			}

			if structDef, exists := structDefs[typeName]; exists && declaredTypeNames[typeName] && structDef.EmbedsError && !typeHasExplicitErrorStringMethod(typeMethods) {
				if methodCount > 0 {
					body.WriteString("\n")
				}
				writeEmbeddedGoErrorMethod(&body)
				methodCount++
			}

			// Generate promoted methods from embedded types
			if structDef, exists := structDefs[typeName]; exists && declaredTypeNames[typeName] {
				existingMethodNames := make(map[string]bool)
				existingRustMethodNames := make(map[string]bool)
				for _, ownMethod := range packageMethods[typeName] {
					existingMethodNames[ownMethod.Name.Name] = true
					existingRustMethodNames[rustMethodName(ownMethod)] = true
				}
				writePromotedMethodForwarders(&body, typeName, structDef, packageMethods, existingMethodNames, existingRustMethodNames, &methodCount)
			}

			body.WriteString("}")
		}

		// Check if this type has or promotes an Error() string method.
		hasErrorMethod := typeHasExplicitErrorStringMethod(methods[typeName])
		if !hasErrorMethod {
			if structDef, exists := structDefs[typeName]; exists && structDef.EmbedsError {
				hasErrorMethod = true
			}
		}

		// If it has Error() method, implement Error trait
		if hasErrorMethod {
			// Track necessary imports
			TrackImport("Error")

			body.WriteString("\n\n")
			body.WriteString("impl StdError for ")
			body.WriteString(rustTypeName)
			body.WriteString(" {}\n")
			// Note: Display impl is already generated by generateStructDisplay
		}

		if declaredTypeNames[typeName] {
			// Generate trait implementations for this type. Consider every local
			// interface declared anywhere in the package, not just the current file:
			// a concrete type in one file (circle.go) implements an interface
			// declared in another (shape.go), exactly like go/types' Basic/Signature/
			// ... implementing the Type interface from type.go. The loop body resolves
			// each name through the package scope (localInterfaceTypesByName) and only
			// emits an impl when currentPackageTypeImplementsInterface holds. The impl
			// belongs with the concrete type declaration; files that only add methods
			// emit inherent impl blocks but must not duplicate trait impls.
			// Sort interface names for deterministic output.
			ifaceNames := packageLocalInterfaceNames(interfaces)
			slices.Sort(ifaceNames)
			pointerWrapperEmitted := false

			for _, ifaceName := range ifaceNames {
				if prunedTypeNames[ifaceName] || localInterfaceTypeIsPruned(ifaceName) {
					continue
				}
				ifaceType := localInterfaceTypesByName(ifaceName)
				if !currentPackageTypeImplementsInterface(typeName, ifaceType) {
					continue
				}
				// The value's own impl is written when the value implements
				// the interface, or when every supertrait is one of this
				// package's, whose impls are written for the value the same
				// way. Another package's trait, io.Writer under a
				// LevelWriter, is implemented for the pointer's wrapper
				// only when only the pointer has the methods (#644).
				if currentPackageValueImplementsInterface(typeName, ifaceType) || !interfaceReachesForeignTrait(ifaceType) {
					body.WriteString("\n\n")
					body.WriteString("impl ")
					body.WriteString(rustInterfaceTraitName(ifaceName))
					body.WriteString(" for ")
					body.WriteString(rustTypeName)
					body.WriteString(" {\n")

					// Generate trait method implementations for directly-declared
					// methods only. Methods inherited from embedded named local
					// interfaces are provided by the supertrait's impl block —
					// duplicating them here would create method-resolution ambiguity.
					for _, method := range explicitInterfaceMethods(ifaceType) {
						writeLocalInterfaceForwardMethodFromTypes(&body, method, rustTypeName)
					}

					writeLocalInterfaceSupportImpl(&body, ifaceName, typeName, ifaceType)
					body.WriteString("}")
				}

				if currentPackagePointerImplementsInterface(typeName, ifaceType) {
					body.WriteString("\n\n")
					writePointerLocalInterfaceWrapper(&body, typeName, ifaceName, ifaceType, !pointerWrapperEmitted)
					pointerWrapperEmitted = true
				}
			}

			var importedIfaceNames []string
			for ifaceName := range importedInterfaceImpls[typeName] {
				importedIfaceNames = append(importedIfaceNames, ifaceName)
			}
			slices.Sort(importedIfaceNames)
			importedTraitMethods := packageMethods[typeName]
			if importedTraitMethods == nil {
				importedTraitMethods = typeMethods
			}
			for _, ifaceName := range importedIfaceNames {
				ifaceType := importedInterfaceImpls[typeName][ifaceName]
				// A method promoted from an embedded field, as Len and
				// Swap are for ByAge struct{ People }, goes through the
				// struct's forwarder (#645).
				promoted := promotedInterfaceMethods(typeName, importedTraitMethods, ifaceType)
				if !typeMethodsImplementTypesInterface(importedTraitMethods, ifaceType) && promoted == nil {
					continue
				}
				body.WriteString("\n\n")
				body.WriteString("impl ")
				body.WriteString(rustInterfaceTraitName(ifaceName))
				body.WriteString(" for ")
				body.WriteString(rustTypeName)
				body.WriteString(" {\n")
				previousTraitTypeMethods := currentTypeMethods
				currentTypeMethods = importedTraitMethods
				for _, ifaceMethod := range explicitInterfaceMethods(ifaceType) {
					mutable := interfaceTraitMethodRequiresMutableReceiver(ifaceName, ifaceMethod.Name(), ifaceMethod)
					if method := methodDeclByName(importedTraitMethods, ifaceMethod.Name()); method != nil {
						TranspileTraitMethodImpl(&body, method, mutable, fileSet, file.Comments)
					} else if promoted[ifaceMethod.Name()] {
						writeTraitForwardMethodFromTypes(&body, ifaceMethod, rustTypeName, mutable)
					}
				}
				currentTypeMethods = previousTraitTypeMethods
				writeLocalInterfaceSupportImpl(&body, ifaceName, typeName, ifaceType)
				body.WriteString("}")
			}

			var importedPointerIfaceNames []string
			for ifaceName := range importedPointerInterfaceImpls[typeName] {
				importedPointerIfaceNames = append(importedPointerIfaceNames, ifaceName)
			}
			slices.Sort(importedPointerIfaceNames)
			for _, ifaceName := range importedPointerIfaceNames {
				ifaceType := importedPointerInterfaceImpls[typeName][ifaceName]
				if !currentPackagePointerImplementsInterface(typeName, ifaceType) || (!typeMethodsImplementTypesInterface(importedTraitMethods, ifaceType) && promotedInterfaceMethodsFor(typeName, importedTraitMethods, ifaceType, true) == nil) {
					continue
				}
				body.WriteString("\n\n")
				writePointerLocalInterfaceWrapper(&body, typeName, ifaceName, ifaceType, !pointerWrapperEmitted)
				pointerWrapperEmitted = true
			}
			// Another package implements its interface for the pointer
			// (crossPackagePointerWrapperTypes); the newtype is this
			// package's to write even when it implements nothing itself.
			if !pointerWrapperEmitted && crossPackagePointerWrapperNeeded(typeInfo, typeName) {
				body.WriteString("\n\n")
				writePointerWrapperStruct(&body, typeName)
				pointerWrapperEmitted = true
			}
		}
		currentTypeMethods = previousTypeMethods
	}

	writeExternalLocalInterfaceImpls(&body, &first, externalLocalInterfaceImpls)

	// Output regular functions
	for _, fn := range functions {
		if isPrunedSourceDecl(fn.Name) {
			continue
		}
		if !first {
			body.WriteString("\n\n")
		}
		first = false
		// Output doc comments if present
		outputComment(&body, fn.Doc, "", true)
		TranspileFunction(&body, fn, fileSet, file.Comments)
	}

	writeNilPointerReceiverMethodHelpers(&body, &first, nilPointerReceiverMethodHelpers, methods, fileSet, file.Comments)

	writeAnonymousStructDefinitions(&body, &first, emittedAnonymousStructs, preexistingAnonymousStructs, preexistingAnonymousStructAliases)
	hoistedSpecs := writeHoistedLocalTypeDecls(&body, &first)
	writeAnonymousInterfaceAssertionTraits(&body, &first)

	if hasInitFunction {
		if !first {
			body.WriteString("\n\n")
		}
		TranspilePackageInitAll(&body, hasGlobals, functionNames)
	}

	writeStructGoValueCloneTraitImpls(&body, &first, types, prunedTypeNames)
	// A hoisted local type can instantiate a generic type too, Holder[Count],
	// which needs its copy traits.
	writeNamedGoTypeParamFieldCloneTraitImpls(&body, &first, append(append([]struct {
		spec *ast.TypeSpec
		decl *ast.GenDecl
	}{}, types...), hoistedSpecs...), prunedTypeNames)

	// Now build the final output with only needed imports
	var output strings.Builder
	helpersForFile := helpers
	if ctx.UsePackageExternalStubs {
		helpersForFile = helpers.withoutSharedStdlibHelpers()
	}
	if ctx.UsePackageHelpers {
		// The package's helper module defines GoSlice once for all files.
		helpersForFile = helpersForFile.withoutGoSlice()
	}
	helpersStr := helpersForFile.GenerateHelpers()
	stubsStr := goSliceStubText(GenerateExternalTypeStubs())
	if strings.Contains(stubsStr, "StdError") {
		imports.Add("Error")
	}
	reserveSiblingRustTypeNames(imports)
	importsStr := imports.GenerateImports()
	output.WriteString(importsStr)
	if importsStr != "" {
		output.WriteString("\n")
	}
	if goSliceModeEnabled() {
		output.WriteString(goSliceVecMacro)
	}
	if usesStdoutPrintMacro(helpersStr) || usesStdoutPrintMacro(body.String()) {
		output.WriteString(goPrintFlushMacro)
	}
	output.WriteString(helpersStr)
	if helpersStr != "" {
		output.WriteString("\n")
	}
	output.WriteString(stubsStr)
	if stubsStr != "" {
		output.WriteString("\n\n")
	}
	output.WriteString(body.String())

	return output.String(), imports, fileExternalPackages
}

func writeStructGoValueCloneTraitImpls(out *strings.Builder, first *bool, types []struct {
	spec *ast.TypeSpec
	decl *ast.GenDecl
}, prunedTypeNames map[string]bool) {
	structs := make([]struct {
		name       string
		structType *ast.StructType
		typeSpec   *ast.TypeSpec
	}, 0)
	for _, t := range types {
		if t.spec == nil || t.spec.Name == nil || t.spec.Assign != 0 || prunedTypeNames[t.spec.Name.Name] {
			continue
		}
		structType, ok := t.spec.Type.(*ast.StructType)
		if !ok {
			structType = definedTypeUnderlyingStructAST(t.spec.Type)
			if structType == nil {
				continue
			}
		}
		structs = append(structs, struct {
			name       string
			structType *ast.StructType
			typeSpec   *ast.TypeSpec
		}{name: t.spec.Name.Name, structType: structType, typeSpec: t.spec})
	}
	if len(structs) == 0 {
		return
	}
	if !structGoValueCloneTraitImplsNeeded() {
		return
	}
	for _, t := range structs {
		if !*first {
			out.WriteString("\n\n")
		}
		*first = false
		generics := rustTypeGenericsForStructGoValueClone(t.typeSpec, t.structType)
		generateStructGoValueClone(out, t.name, generics)
	}
}

func structGoValueCloneTraitImplsNeeded() bool {
	if helpers := activeHelperTracker(); helpers != nil && helpers.needsGoValueClone {
		return true
	}
	if ctx := GetTranspileContext(); ctx != nil && ctx.UsePackageExternalStubs {
		NeedGoValueClone()
		return true
	}
	return false
}

func writeNamedGoTypeParamFieldCloneTraitImpls(out *strings.Builder, first *bool, typeSpecs []struct {
	spec *ast.TypeSpec
	decl *ast.GenDecl
}, prunedTypeNames map[string]bool) {
	helpers := activeHelperTracker()
	if helpers == nil || !helpers.needsGoTypeParamFieldClone {
		return
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.info == nil {
		return
	}
	for _, item := range typeSpecs {
		typeSpec := item.spec
		if typeSpec == nil || typeSpec.Name == nil || typeSpec.Assign != 0 || prunedTypeNames[typeSpec.Name.Name] || typeSpec.TypeParams != nil {
			continue
		}
		obj, ok := typeInfo.info.Defs[typeSpec.Name].(*types.TypeName)
		if !ok || obj == nil {
			continue
		}
		named, ok := types.Unalias(obj.Type()).(*types.Named)
		if !ok {
			continue
		}
		keepsHandle := false
		customValueClone := false
		switch named.Underlying().(type) {
		case *types.Basic:
		case *types.Array:
			customValueClone = true
		case *types.Slice, *types.Map, *types.Pointer, *types.Chan:
			keepsHandle = true
		default:
			continue
		}
		if !*first {
			out.WriteString("\n\n")
		}
		*first = false
		rustName := RustTypeNameForUse(typeSpec.Name.Name)
		if isLocalHoistedNewtype(obj) && !localScalarTypeIsHoisted(obj) {
			rustName = localScalarTypeModuleName(obj) + "::" + rustName
		}
		out.WriteString("impl GoValueClone for ")
		out.WriteString(rustName)
		out.WriteString(" {\n    fn go_value_clone(&self) -> Self { self")
		if customValueClone {
			out.WriteString(".__go_value_clone()")
		} else {
			out.WriteString(".clone()")
		}
		out.WriteString(" }\n}\n\nimpl GoTypeParamFieldClone for ")
		out.WriteString(rustName)
		out.WriteString(" {\n    const GO_COPY_KEEPS_HANDLE: bool = ")
		if keepsHandle {
			out.WriteString("true")
		} else {
			out.WriteString("false")
		}
		out.WriteString(";\n")
		writeGoTypeParamFieldCloneMethod(out, keepsHandle)
		out.WriteString("}")
	}
}

func reserveFileRustTypeNames(imports *ImportTracker, types []struct {
	spec *ast.TypeSpec
	decl *ast.GenDecl
}) {
	if imports == nil {
		return
	}
	for _, t := range types {
		if t.spec == nil || t.spec.Name == nil {
			continue
		}
		if isPrunedSourceDecl(t.spec.Name) {
			continue
		}
		imports.ReserveName(RustTypeNameForUse(t.spec.Name.Name))
	}
}

func reserveSiblingRustTypeNames(imports *ImportTracker) {
	if imports == nil {
		return
	}
	ctx := GetTranspileContext()
	if ctx == nil || ctx.Package == nil || ctx.CurrentModuleName == "" {
		return
	}
	for typeName, moduleName := range ctx.Package.TypeModuleNames {
		if moduleName == "" || moduleName == ctx.CurrentModuleName {
			continue
		}
		imports.ReserveName(RustTypeNameForUse(typeName))
	}
}

func currentPackageMethodsForPromotion() map[string][]*ast.FuncDecl {
	if currentContext != nil && currentContext.Package != nil && len(currentContext.Package.MethodsByType) > 0 {
		return currentContext.Package.MethodsByType
	}
	return nil
}

func writeAnonymousStructPromotedMethods(out *strings.Builder, typeName string) {
	structDef, exists := structDefs[typeName]
	if !exists || len(structDef.EmbeddedTypes) == 0 {
		return
	}

	var methods strings.Builder
	methodCount := 0
	writePromotedMethodForwarders(&methods, typeName, structDef, currentPackageMethodsForPromotion(), nil, nil, &methodCount)
	if methodCount == 0 {
		return
	}

	out.WriteString("\n")
	out.WriteString("impl ")
	out.WriteString(typeName)
	out.WriteString(" {\n")
	out.WriteString(methods.String())
	out.WriteString("}\n")
}

// hoistedLocalTypeDecls holds the declarations of the defined basic types
// declared in the functions of the file being written, type Celsius
// float64 in main, which are written at the top level after the functions.
var hoistedLocalTypeDecls []string

var hoistedLocalTypeNames = map[string]bool{}

// hoistedLocalTypeSpecs are the type specs of hoistedLocalTypeDecls, for
// the passes that write trait impls for the file's top-level types.
var hoistedLocalTypeSpecs []struct {
	spec *ast.TypeSpec
	decl *ast.GenDecl
}

// hoistLocalTypeDecl declares the function-local defined type of typeSpec
// at the top level, as a package-level one is declared, once however many
// times the function's body is written. localScalarTypeIsHoisted lets only
// a name the package has once through.
func hoistLocalTypeDecl(typeSpec *ast.TypeSpec, genDecl *ast.GenDecl) {
	name := typeSpec.Name.Name
	if hoistedLocalTypeNames[name] {
		return
	}
	hoistedLocalTypeNames[name] = true
	var decl strings.Builder
	TranspileTypeDecl(&decl, typeSpec, genDecl)
	hoistedLocalTypeDecls = append(hoistedLocalTypeDecls, decl.String())
	hoistedLocalTypeSpecs = append(hoistedLocalTypeSpecs, struct {
		spec *ast.TypeSpec
		decl *ast.GenDecl
	}{typeSpec, genDecl})
}

// localScalarTypeModules names the module each function-local defined basic
// type that is not hoisted under its own name is declared in.
var localScalarTypeModules = map[types.Object]string{}

// localScalarTypeModuleCounts counts the modules of each package's types in
// localScalarTypeModules, which number its modules from 1.
var localScalarTypeModuleCounts = map[*types.Package]int{}

// hoistedLocalTypeModules is the set of the modules hoistedLocalTypeDecls
// declares for the file being written.
var hoistedLocalTypeModules = map[string]bool{}

// localScalarTypeModuleName returns the name of the module the
// function-local defined basic type obj is declared in when another type
// of the package has its name.
func localScalarTypeModuleName(obj types.Object) string {
	if name, ok := localScalarTypeModules[obj]; ok {
		return name
	}
	localScalarTypeModuleCounts[obj.Pkg()]++
	name := fmt.Sprintf("__go_local_type_%d", localScalarTypeModuleCounts[obj.Pkg()])
	localScalarTypeModules[obj] = name
	return name
}

// hoistLocalTypeDeclInModule declares the function-local defined type of
// typeSpec at the top level, in a module of its own, and returns the
// module's name. type T int in two functions is two tuple structs named
// T, which the top-level helpers name by their modules and each function
// imports its own of.
func hoistLocalTypeDeclInModule(typeSpec *ast.TypeSpec, genDecl *ast.GenDecl, obj types.Object) string {
	moduleName := localScalarTypeModuleName(obj)
	if hoistedLocalTypeModules[moduleName] {
		return moduleName
	}
	hoistedLocalTypeModules[moduleName] = true
	var decl strings.Builder
	decl.WriteString("pub mod ")
	decl.WriteString(moduleName)
	decl.WriteString(" {\n#[allow(unused_imports)]\nuse super::*;\n\n")
	TranspileTypeDecl(&decl, typeSpec, genDecl)
	decl.WriteString("\n}")
	hoistedLocalTypeDecls = append(hoistedLocalTypeDecls, decl.String())
	hoistedLocalTypeSpecs = append(hoistedLocalTypeSpecs, struct {
		spec *ast.TypeSpec
		decl *ast.GenDecl
	}{typeSpec, genDecl})
	return moduleName
}

// writeHoistedLocalTypeDecls writes the hoisted declarations and returns
// their type specs, which the trait-impl passes take with the file's own.
func writeHoistedLocalTypeDecls(body *strings.Builder, first *bool) []struct {
	spec *ast.TypeSpec
	decl *ast.GenDecl
} {
	for _, decl := range hoistedLocalTypeDecls {
		if !*first {
			body.WriteString("\n\n")
		}
		*first = false
		body.WriteString(decl)
	}
	specs := hoistedLocalTypeSpecs
	hoistedLocalTypeDecls = nil
	hoistedLocalTypeNames = map[string]bool{}
	hoistedLocalTypeModules = map[string]bool{}
	hoistedLocalTypeSpecs = nil
	return specs
}

func snapshotAnonymousStructNames() map[string]bool {
	names := make(map[string]bool, len(anonymousStructs))
	for name := range anonymousStructs {
		names[name] = true
	}
	return names
}

func snapshotAnonymousStructAliasNames() map[string]bool {
	names := make(map[string]bool, len(anonymousStructAliases))
	for name := range anonymousStructAliases {
		names[name] = true
	}
	return names
}

// writingTopLevelAnonymousStructs is set while writeAnonymousStructDefinitions
// writes the anonymous structs at the top of the crate, where the alias a
// function gives a struct type it declares, type Base = AnonymousStruct1,
// is not in scope: a field of type Base is written as AnonymousStruct1.
var writingTopLevelAnonymousStructs bool

func writeAnonymousStructDefinitions(body *strings.Builder, first *bool, emitted map[string]bool, preexistingStructs map[string]bool, preexistingAliases map[string]bool) {
	previousWriting := writingTopLevelAnonymousStructs
	writingTopLevelAnonymousStructs = true
	defer func() { writingTopLevelAnonymousStructs = previousWriting }()
	var anonTypeNames []string
	for typeName := range anonymousStructs {
		if !emitted[typeName] && !preexistingStructs[typeName] {
			anonTypeNames = append(anonTypeNames, typeName)
		}
	}
	slices.Sort(anonTypeNames)

	for _, typeName := range anonTypeNames {
		structType := anonymousStructs[typeName]
		if !*first {
			body.WriteString("\n\n")
		}
		*first = false
		// A compared anonymous struct gets equality as a named one does.
		comparedName := ""
		if anonymousStructIsCompared(structType) || anonymousStructAliasIsCompared(typeName) || comparableStructTypes[typeName] || anonymousStructIsPackageMapKey(structType) {
			comparedName = typeName
			comparableStructTypes[typeName] = true
		}
		writeStructDerive(body, comparedName, structType, true)
		body.WriteString("pub struct ")
		body.WriteString(typeName)
		body.WriteString(" {\n")

		for fieldIndex, field := range structType.Fields.List {
			if len(field.Names) > 0 {
				// Handle multiple names on one line (e.g., X, Y int)
				for nameIndex, name := range field.Names {
					body.WriteString("    pub ")
					body.WriteString(rustStructFieldName(name, fieldIndex, nameIndex))
					body.WriteString(": ")
					if fieldInfo, ok := goPtrArrayFieldInfoForStructField(nil, structType, typeName, name.Name); ok {
						body.WriteString(goPtrArrayFieldRustType(fieldInfo))
					} else if fieldInfo, ok := sliceElemPtrFieldInfoForAnonymousStructField(structType, name.Name); ok {
						NeedSliceElemPtr()
						body.WriteString("GoPtr<")
						body.WriteString(sliceElemPtrFieldElemRustType(fieldInfo))
						body.WriteString(">")
					} else {
						body.WriteString(GoTypeToRust(field.Type))
					}
					body.WriteString(",\n")
				}
			} else {
				name := ast.NewIdent(getEmbeddedFieldName(field.Type))
				body.WriteString("    pub ")
				body.WriteString(rustStructFieldName(name, fieldIndex, 0))
				body.WriteString(": ")
				fieldName := getEmbeddedFieldName(field.Type)
				if fieldInfo, ok := goPtrArrayFieldInfoForStructField(nil, structType, typeName, fieldName); ok {
					body.WriteString(goPtrArrayFieldRustType(fieldInfo))
				} else if fieldInfo, ok := sliceElemPtrFieldInfoForAnonymousStructField(structType, fieldName); ok {
					NeedSliceElemPtr()
					body.WriteString("GoPtr<")
					body.WriteString(sliceElemPtrFieldElemRustType(fieldInfo))
					body.WriteString(">")
				} else {
					body.WriteString(GoTypeToRust(field.Type))
				}
				body.WriteString(",\n")
			}
		}

		body.WriteString("}\n")
		if comparedName != "" {
			generateStructPartialEq(body, typeName, structType, rustTypeGenerics{})
		}
		// A struct type declared in a function and used as a map key needs
		// the Ord a BTreeMap key does (#325).
		generateStructOrd(body, typeName, structType, rustTypeGenerics{})
		generateStructValueClone(body, typeName, structType, rustTypeGenerics{})
		writeAnonymousStructPromotedMethods(body, typeName)
		body.WriteString("\n")
		generateStructDefault(body, nil, typeName, structType, rustTypeGenerics{})
		body.WriteString("\n")
		generateStructDisplay(body, typeName, structType, rustTypeGenerics{})
		generateStructJsonDecode(body, typeName, structType, rustTypeGenerics{})
		writeAnonymousStructEmbeddedInterfaceImpls(body, typeName, structType)
		emitted[typeName] = true
	}

	var aliasNames []string
	for aliasName, targetName := range anonymousStructAliases {
		targetAvailable := emitted[targetName] || preexistingStructs[targetName]
		if emitted["alias:"+aliasName] || preexistingAliases[aliasName] || !targetAvailable {
			continue
		}
		aliasNames = append(aliasNames, aliasName)
	}
	slices.Sort(aliasNames)
	for _, aliasName := range aliasNames {
		if !*first {
			body.WriteString("\n\n")
		}
		*first = false
		if ast.IsExported(aliasName) {
			body.WriteString("pub ")
		} else {
			body.WriteString("pub(crate) ")
		}
		body.WriteString("type ")
		body.WriteString(aliasName)
		body.WriteString(" = ")
		body.WriteString(anonymousStructAliases[aliasName])
		body.WriteString(";\n")
		emitted["alias:"+aliasName] = true
	}
}
