package main

import (
	"go/ast"
	"go/token"
	"go/types"
	"sort"
	"strconv"
	"strings"
)

// TranspileSession holds run-scoped state shared across package transpilation.
type TranspileSession struct {
	TypeInfo                    *TypeInfo
	PackageMapping              map[string]string            // Go import path -> Rust crate name
	PackageTypeModuleNames      map[string]map[string]string // Go import path -> Go type name -> Rust module name
	SliceElemPtrReturnFuncNames map[string]sliceElemPtrReturnInfo
	GoPtrParamFuncNames         map[string]map[int]string
	GoPtrSlotParamFuncNames     map[string]map[int]string
	GoPtrReturnFuncNames        map[string]map[int]goPtrResultInfo
	SliceElemPtrFields          map[string]sliceElemPtrFieldInfo
	SliceElemPtrSliceFields     map[string]sliceElemPtrSliceFieldInfo
	GoPtrArrayFields            map[string]goPtrArrayFieldInfo
	GeneratedGoPtrFields        map[string]bool
	// HelperBindingTypeRenames maps a package path and a type name in that
	// package to the Rust name the type is written under, for a type that
	// would be a tuple struct named like a generated helper's binding (#335).
	// The package loader shares one map across the program's packages, so a
	// dependent writes a dependency's type under the dependency's name.
	HelperBindingTypeRenames map[string]map[string]string
	// ProgramFormatsWithPlusV says a package of the program formats with
	// %+v, so a struct of any package prints with its field names under
	// it, wherever the %+v is (#330).
	ProgramFormatsWithPlusV bool
	// ProgramCallsRecover says a package of the program, its own or one of
	// its dependencies, calls recover, so a panic in any package raises its
	// value itself, which recover gives back, and not only its text.
	ProgramCallsRecover bool
}

// PackageState holds package-scoped registries that should be shared across files.
type PackageState struct {
	FunctionSignatures            map[string]*FunctionSignature
	FunctionNameOverrides         map[string]string
	FunctionBoundKinds            map[*ast.FuncDecl]genericMethodBoundKind
	LocalInterfaceGoValueClone    map[string]bool
	LocalInterfaceGoComparable    map[string]bool
	LocalInterfaceMapKeyTypes     map[string]bool
	GlobalNameOverrides           map[string]string
	MethodNameOverrides           map[string]string
	MethodsByType                 map[string][]*ast.FuncDecl
	ErrorImplTypes                map[string]bool
	StringerImplTypes             map[string]bool
	InterfaceTypes                map[string]bool
	TypeDefinitions               map[string]string
	TypeDefinitionUnderlyingTypes map[string]types.Type
	TypeAliases                   map[string]bool
	TypeModuleNames               map[string]string
	// LocalTypeModuleNames maps the position of the name of a type
	// declared in a function body to the module of the function's file,
	// for the function-local defined basic types hoisted to that module's
	// top level. Two such types can share a name.
	LocalTypeModuleNames          map[token.Pos]string
	MethodDeclModuleNames         map[*ast.FuncDecl]string
	FunctionTypeAliases           map[string]bool
	FunctionTypeAliasBoxTypes     map[string]string
	SliceElemPtrReturnFuncs       map[*types.Func]sliceElemPtrReturnInfo
	SliceElemPtrReturnFuncNames   map[string]sliceElemPtrReturnInfo
	SliceElemPtrResultFuncs       map[*types.Func]map[int]sliceElemPtrReturnInfo
	SliceElemPtrResultFuncNames   map[string]map[int]sliceElemPtrReturnInfo
	SliceElemPtrSliceReturnFuncs  map[*types.Func]sliceElemPtrSliceReturnInfo
	SliceElemPtrSliceParamFuncs   map[*types.Func]map[int]string
	GoPtrParamFuncs               map[*types.Func]map[int]string
	GoPtrSlotParamFuncs           map[*types.Func]map[int]string
	GoPtrReturnFuncs              map[*types.Func]map[int]goPtrResultInfo
	GoPtrReturnFuncNames          map[string]map[int]goPtrResultInfo
	FunctionValueGoPtrParamObjs   map[types.Object]map[int]goPtrResultInfo
	SliceElemPtrFields            map[string]sliceElemPtrFieldInfo
	SliceElemPtrSliceFields       map[string]sliceElemPtrSliceFieldInfo
	GoPtrArrayFields              map[string]goPtrArrayFieldInfo
	GoPtrArrayLocalObjs           map[types.Object]goPtrArrayFieldInfo
	GeneratedGoPtrFields          map[string]bool
	PackageGlobalGoPtrElemRust    map[string]string
	ArrayElemPtrResultFuncs       map[*types.Func]map[int]arrayElemPtrInfo
	ArrayElemPtrResultFuncNames   map[string]map[int]arrayElemPtrInfo
	MapKeyStructTypes             map[string]bool
	ComparableStructTypes         map[string]bool
	PointerComparablePointeeTypes map[string]bool
	PackageConstants              map[string]string
	PackageConstantTypeNames      map[string]string
	ConstantNameOverrides         map[string]string
	GoPackageImports              map[string]string
	ExternalPackages              map[string]bool
	StructDefs                    map[string]*StructDef
	EmbeddedFields                map[string]map[string]string
	AnonymousStructCounter        int
	AnonymousStructs              map[string]*ast.StructType
	AnonymousStructTypeMap        map[string]string
	AnonymousStructModuleNames    map[string]string
	AnonymousStructAliases        map[string]string
	ImportedInterfaceImpls        map[string]map[string]*types.Interface
	ImportedPointerInterfaceImpls map[string]map[string]*types.Interface
	ExternalLocalInterfaceImpls   map[string]map[string]externalLocalInterfaceImpl
	ExternalTypeStubs             map[string]bool
	ExternalTypeStubInterfaces    map[string]bool
	ExternalTypeStubIntegerTypes  map[string]string
	ExternalTypeStubTupleTypes    map[string]string
	ExternalTypeStubFields        map[string]map[string]string
	ExternalTypeStubMethods       map[string]map[string]externalTypeStubMethod
	ExternalTypeStubConversions   map[string]map[string]bool
	ExternalPackageStubs          map[string]*externalPackageStub
	ExternalErrorSentinels        map[string]externalErrorSentinel
	// ConcurrentWrappers says this package's Rust uses Arc/GoCell wrappers.
	// Shared stdlib stubs use the merged value, not the ambient detector.
	ConcurrentWrappers         bool
	JsonDecodeSupportNeeded    bool
	Helpers                    *HelperTracker
	GeneratedCrateDependencies map[string]bool
}

// FileState holds file-scoped scratch state for a single transpilation pass.
type FileState struct {
	Imports                      *ImportTracker
	Helpers                      *HelperTracker
	FileSet                      *token.FileSet
	StatementPreprocessor        *StatementPreprocessor
	RangeLoopVars                map[string]string
	RangeLoopVarGoTypes          map[string]types.Type
	LocalRangeElemRustTypes      map[string]string
	LocalCollectionKinds         map[string]string
	LocalMapKeyRustTypes         map[string]string
	LocalMapValueRustTypes       map[string]string
	LocalMapValueKeepHandle      map[string]bool
	LocalZeroMapVars             map[string]bool
	LocalConstants               map[string]string
	LocalInterfaces              map[string]bool
	CurrentReceiver              string
	CurrentReceiverType          string
	CurrentReceiverRustAlias     string
	CurrentReceiverAliasIsHandle bool
	CurrentTypeMethods           []*ast.FuncDecl
	CurrentFunctionHasDefer      bool
	CurrentCaptureRenames        map[string]string
	ExternalTypeStubs            map[string]bool
	ExternalTypeStubInterfaces   map[string]bool
	ExternalTypeStubIntegerTypes map[string]string
	ExternalTypeStubTupleTypes   map[string]string
	ExternalTypeStubFields       map[string]map[string]string
	ExternalTypeStubMethods      map[string]map[string]externalTypeStubMethod
	ExternalTypeStubConversions  map[string]map[string]bool
	ExternalPackageStubs         map[string]*externalPackageStub
	PendingLoopLabel             string
	BreakTargetStack             []string
	SwitchBreakLabelCounter      int
	HasInitFunction              bool
	LabeledLoopPost              map[string]ast.Stmt
	ForPostStack                 []ast.Stmt
}

// TranspileContext holds the active session/package/file state for a transpilation call.
type TranspileContext struct {
	Session                    *TranspileSession
	Package                    *PackageState
	File                       *FileState
	Imports                    *ImportTracker
	Helpers                    *HelperTracker
	PackageMapping             map[string]string // Go import path -> Rust crate name
	UsePackageExternalStubs    bool
	UsePackageHelpers          bool
	DeferErrorSentinelRegistry bool
	CurrentModuleName          string
}

func NewTranspileSession(typeInfo *TypeInfo, packageMapping map[string]string) *TranspileSession {
	return &TranspileSession{
		TypeInfo:                    typeInfo,
		PackageMapping:              packageMapping,
		SliceElemPtrReturnFuncNames: make(map[string]sliceElemPtrReturnInfo),
		GoPtrParamFuncNames:         make(map[string]map[int]string),
		GoPtrSlotParamFuncNames:     make(map[string]map[int]string),
		GoPtrReturnFuncNames:        make(map[string]map[int]goPtrResultInfo),
		SliceElemPtrFields:          make(map[string]sliceElemPtrFieldInfo),
		SliceElemPtrSliceFields:     make(map[string]sliceElemPtrSliceFieldInfo),
		GoPtrArrayFields:            make(map[string]goPtrArrayFieldInfo),
		GeneratedGoPtrFields:        make(map[string]bool),
		HelperBindingTypeRenames:    make(map[string]map[string]string),
	}
}

func NewPackageState() *PackageState {
	return &PackageState{
		FunctionSignatures:            make(map[string]*FunctionSignature),
		FunctionNameOverrides:         make(map[string]string),
		FunctionBoundKinds:            make(map[*ast.FuncDecl]genericMethodBoundKind),
		LocalInterfaceGoValueClone:    make(map[string]bool),
		LocalInterfaceGoComparable:    make(map[string]bool),
		LocalInterfaceMapKeyTypes:     make(map[string]bool),
		GlobalNameOverrides:           make(map[string]string),
		MethodNameOverrides:           make(map[string]string),
		MethodsByType:                 make(map[string][]*ast.FuncDecl),
		ErrorImplTypes:                make(map[string]bool),
		StringerImplTypes:             make(map[string]bool),
		InterfaceTypes:                make(map[string]bool),
		TypeDefinitions:               make(map[string]string),
		TypeDefinitionUnderlyingTypes: make(map[string]types.Type),
		TypeAliases:                   make(map[string]bool),
		TypeModuleNames:               make(map[string]string),
		FunctionTypeAliases:           make(map[string]bool),
		FunctionTypeAliasBoxTypes:     make(map[string]string),
		SliceElemPtrReturnFuncs:       make(map[*types.Func]sliceElemPtrReturnInfo),
		SliceElemPtrReturnFuncNames:   make(map[string]sliceElemPtrReturnInfo),
		SliceElemPtrResultFuncs:       make(map[*types.Func]map[int]sliceElemPtrReturnInfo),
		SliceElemPtrResultFuncNames:   make(map[string]map[int]sliceElemPtrReturnInfo),
		SliceElemPtrSliceReturnFuncs:  make(map[*types.Func]sliceElemPtrSliceReturnInfo),
		SliceElemPtrSliceParamFuncs:   make(map[*types.Func]map[int]string),
		GoPtrParamFuncs:               make(map[*types.Func]map[int]string),
		GoPtrSlotParamFuncs:           make(map[*types.Func]map[int]string),
		GoPtrReturnFuncs:              make(map[*types.Func]map[int]goPtrResultInfo),
		GoPtrReturnFuncNames:          make(map[string]map[int]goPtrResultInfo),
		FunctionValueGoPtrParamObjs:   make(map[types.Object]map[int]goPtrResultInfo),
		SliceElemPtrFields:            make(map[string]sliceElemPtrFieldInfo),
		SliceElemPtrSliceFields:       make(map[string]sliceElemPtrSliceFieldInfo),
		GoPtrArrayFields:              make(map[string]goPtrArrayFieldInfo),
		GoPtrArrayLocalObjs:           make(map[types.Object]goPtrArrayFieldInfo),
		GeneratedGoPtrFields:          make(map[string]bool),
		PackageGlobalGoPtrElemRust:    make(map[string]string),
		ArrayElemPtrResultFuncs:       make(map[*types.Func]map[int]arrayElemPtrInfo),
		ArrayElemPtrResultFuncNames:   make(map[string]map[int]arrayElemPtrInfo),
		MapKeyStructTypes:             make(map[string]bool),
		ComparableStructTypes:         make(map[string]bool),
		PointerComparablePointeeTypes: make(map[string]bool),
		PackageConstants:              make(map[string]string),
		PackageConstantTypeNames:      make(map[string]string),
		ConstantNameOverrides:         make(map[string]string),
		GoPackageImports:              make(map[string]string),
		ExternalPackages:              make(map[string]bool),
		StructDefs:                    make(map[string]*StructDef),
		EmbeddedFields:                make(map[string]map[string]string),
		AnonymousStructs:              make(map[string]*ast.StructType),
		AnonymousStructTypeMap:        make(map[string]string),
		AnonymousStructModuleNames:    make(map[string]string),
		AnonymousStructAliases:        make(map[string]string),
		ImportedInterfaceImpls:        make(map[string]map[string]*types.Interface),
		ImportedPointerInterfaceImpls: make(map[string]map[string]*types.Interface),
		ExternalLocalInterfaceImpls:   make(map[string]map[string]externalLocalInterfaceImpl),
		ExternalTypeStubs:             make(map[string]bool),
		ExternalTypeStubInterfaces:    make(map[string]bool),
		ExternalTypeStubIntegerTypes:  make(map[string]string),
		ExternalTypeStubTupleTypes:    make(map[string]string),
		ExternalTypeStubFields:        make(map[string]map[string]string),
		ExternalTypeStubMethods:       make(map[string]map[string]externalTypeStubMethod),
		ExternalTypeStubConversions:   make(map[string]map[string]bool),
		ExternalPackageStubs:          make(map[string]*externalPackageStub),
		ExternalErrorSentinels:        make(map[string]externalErrorSentinel),
		ConcurrentWrappers:            NeedsConcurrentWrapper(),
		Helpers:                       &HelperTracker{},
		GeneratedCrateDependencies:    make(map[string]bool),
	}
}

func NewFileState(imports *ImportTracker, helpers *HelperTracker, statementPreprocessor *StatementPreprocessor) *FileState {
	if imports == nil {
		imports = NewImportTracker()
	}
	if helpers == nil {
		helpers = &HelperTracker{}
	}
	var fileSet *token.FileSet
	if statementPreprocessor != nil {
		fileSet = statementPreprocessor.fileSet
	}
	return &FileState{
		Imports:                      imports,
		Helpers:                      helpers,
		FileSet:                      fileSet,
		StatementPreprocessor:        statementPreprocessor,
		RangeLoopVars:                make(map[string]string),
		RangeLoopVarGoTypes:          make(map[string]types.Type),
		LocalRangeElemRustTypes:      make(map[string]string),
		LocalCollectionKinds:         make(map[string]string),
		LocalMapKeyRustTypes:         make(map[string]string),
		LocalMapValueRustTypes:       make(map[string]string),
		LocalMapValueKeepHandle:      make(map[string]bool),
		LocalZeroMapVars:             make(map[string]bool),
		LocalConstants:               make(map[string]string),
		LocalInterfaces:              make(map[string]bool),
		ExternalTypeStubs:            make(map[string]bool),
		ExternalTypeStubInterfaces:   make(map[string]bool),
		ExternalTypeStubIntegerTypes: make(map[string]string),
		ExternalTypeStubTupleTypes:   make(map[string]string),
		ExternalTypeStubFields:       make(map[string]map[string]string),
		ExternalTypeStubMethods:      make(map[string]map[string]externalTypeStubMethod),
		ExternalTypeStubConversions:  make(map[string]map[string]bool),
		ExternalPackageStubs:         make(map[string]*externalPackageStub),
		CurrentTypeMethods:           []*ast.FuncDecl{},
		LabeledLoopPost:              make(map[string]ast.Stmt),
	}
}

// Global context for the current transpilation
var currentContext *TranspileContext

// SetTranspileContext sets the global transpile context
func SetTranspileContext(ctx *TranspileContext) {
	if currentContext != nil {
		currentContext.captureCompatibilityState()
	}
	currentContext = ctx
	if currentContext != nil {
		currentContext.ensureDefaults()
		currentContext.applyCompatibilityState()
	}
}

// GetTranspileContext returns the current transpile context
func GetTranspileContext() *TranspileContext {
	return currentContext
}

func isSourceMappedPackagePath(pkgPath string) bool {
	ctx := GetTranspileContext()
	if ctx == nil || ctx.PackageMapping == nil {
		return false
	}
	return ctx.PackageMapping[pkgPath] != ""
}

func TrackGeneratedCrateDependency(crateName string) {
	if crateName == "" {
		return
	}
	ctx := GetTranspileContext()
	if ctx == nil || ctx.Package == nil {
		return
	}
	if ctx.Package.GeneratedCrateDependencies == nil {
		ctx.Package.GeneratedCrateDependencies = make(map[string]bool)
	}
	ctx.Package.GeneratedCrateDependencies[crateName] = true
}

func isStubBackedStdlibPackagePath(pkgPath string) bool {
	return isStdlibPackage(pkgPath) && !isSourceMappedPackagePath(pkgPath)
}

func (ctx *TranspileContext) ensureDefaults() {
	if ctx.Session != nil && ctx.PackageMapping == nil {
		ctx.PackageMapping = ctx.Session.PackageMapping
	}
	if ctx.Session != nil {
		if ctx.Session.SliceElemPtrReturnFuncNames == nil {
			ctx.Session.SliceElemPtrReturnFuncNames = make(map[string]sliceElemPtrReturnInfo)
		}
		if ctx.Session.GoPtrParamFuncNames == nil {
			ctx.Session.GoPtrParamFuncNames = make(map[string]map[int]string)
		}
		if ctx.Session.GoPtrSlotParamFuncNames == nil {
			ctx.Session.GoPtrSlotParamFuncNames = make(map[string]map[int]string)
		}
		if ctx.Session.GoPtrReturnFuncNames == nil {
			ctx.Session.GoPtrReturnFuncNames = make(map[string]map[int]goPtrResultInfo)
		}
		if ctx.Session.SliceElemPtrFields == nil {
			ctx.Session.SliceElemPtrFields = make(map[string]sliceElemPtrFieldInfo)
		}
		if ctx.Session.SliceElemPtrSliceFields == nil {
			ctx.Session.SliceElemPtrSliceFields = make(map[string]sliceElemPtrSliceFieldInfo)
		}
		if ctx.Session.GoPtrArrayFields == nil {
			ctx.Session.GoPtrArrayFields = make(map[string]goPtrArrayFieldInfo)
		}
		if ctx.Session.GeneratedGoPtrFields == nil {
			ctx.Session.GeneratedGoPtrFields = make(map[string]bool)
		}
	}
	if ctx.Package != nil {
		if ctx.Package.FunctionSignatures == nil {
			ctx.Package.FunctionSignatures = make(map[string]*FunctionSignature)
		}
		if ctx.Package.FunctionNameOverrides == nil {
			ctx.Package.FunctionNameOverrides = make(map[string]string)
		}
		if ctx.Package.FunctionBoundKinds == nil {
			ctx.Package.FunctionBoundKinds = make(map[*ast.FuncDecl]genericMethodBoundKind)
		}
		if ctx.Package.LocalInterfaceGoValueClone == nil {
			ctx.Package.LocalInterfaceGoValueClone = make(map[string]bool)
		}
		if ctx.Package.LocalInterfaceGoComparable == nil {
			ctx.Package.LocalInterfaceGoComparable = make(map[string]bool)
		}
		if ctx.Package.LocalInterfaceMapKeyTypes == nil {
			ctx.Package.LocalInterfaceMapKeyTypes = make(map[string]bool)
		}
		if ctx.Package.GlobalNameOverrides == nil {
			ctx.Package.GlobalNameOverrides = make(map[string]string)
		}
		if ctx.Package.MethodNameOverrides == nil {
			ctx.Package.MethodNameOverrides = make(map[string]string)
		}
		if ctx.Package.SliceElemPtrReturnFuncs == nil {
			ctx.Package.SliceElemPtrReturnFuncs = make(map[*types.Func]sliceElemPtrReturnInfo)
		}
		if ctx.Package.SliceElemPtrReturnFuncNames == nil {
			ctx.Package.SliceElemPtrReturnFuncNames = make(map[string]sliceElemPtrReturnInfo)
		}
		if ctx.Package.SliceElemPtrSliceReturnFuncs == nil {
			ctx.Package.SliceElemPtrSliceReturnFuncs = make(map[*types.Func]sliceElemPtrSliceReturnInfo)
		}
		if ctx.Package.SliceElemPtrSliceParamFuncs == nil {
			ctx.Package.SliceElemPtrSliceParamFuncs = make(map[*types.Func]map[int]string)
		}
		if ctx.Package.GoPtrParamFuncs == nil {
			ctx.Package.GoPtrParamFuncs = make(map[*types.Func]map[int]string)
		}
		if ctx.Package.GoPtrSlotParamFuncs == nil {
			ctx.Package.GoPtrSlotParamFuncs = make(map[*types.Func]map[int]string)
		}
		if ctx.Package.GoPtrReturnFuncs == nil {
			ctx.Package.GoPtrReturnFuncs = make(map[*types.Func]map[int]goPtrResultInfo)
		}
		if ctx.Package.GoPtrReturnFuncNames == nil {
			ctx.Package.GoPtrReturnFuncNames = make(map[string]map[int]goPtrResultInfo)
		}
		if ctx.Package.FunctionValueGoPtrParamObjs == nil {
			ctx.Package.FunctionValueGoPtrParamObjs = make(map[types.Object]map[int]goPtrResultInfo)
		}
		if ctx.Package.SliceElemPtrFields == nil {
			ctx.Package.SliceElemPtrFields = make(map[string]sliceElemPtrFieldInfo)
		}
		if ctx.Package.SliceElemPtrSliceFields == nil {
			ctx.Package.SliceElemPtrSliceFields = make(map[string]sliceElemPtrSliceFieldInfo)
		}
		if ctx.Package.GoPtrArrayFields == nil {
			ctx.Package.GoPtrArrayFields = make(map[string]goPtrArrayFieldInfo)
		}
		if ctx.Package.GoPtrArrayLocalObjs == nil {
			ctx.Package.GoPtrArrayLocalObjs = make(map[types.Object]goPtrArrayFieldInfo)
		}
		if ctx.Package.GeneratedGoPtrFields == nil {
			ctx.Package.GeneratedGoPtrFields = make(map[string]bool)
		}
		if ctx.Package.ArrayElemPtrResultFuncs == nil {
			ctx.Package.ArrayElemPtrResultFuncs = make(map[*types.Func]map[int]arrayElemPtrInfo)
		}
		if ctx.Package.ArrayElemPtrResultFuncNames == nil {
			ctx.Package.ArrayElemPtrResultFuncNames = make(map[string]map[int]arrayElemPtrInfo)
		}
		if ctx.Package.MethodsByType == nil {
			ctx.Package.MethodsByType = make(map[string][]*ast.FuncDecl)
		}
		if ctx.Package.ErrorImplTypes == nil {
			ctx.Package.ErrorImplTypes = make(map[string]bool)
		}
		if ctx.Package.StringerImplTypes == nil {
			ctx.Package.StringerImplTypes = make(map[string]bool)
		}
		if ctx.Package.InterfaceTypes == nil {
			ctx.Package.InterfaceTypes = make(map[string]bool)
		}
		if ctx.Package.TypeDefinitions == nil {
			ctx.Package.TypeDefinitions = make(map[string]string)
		}
		if ctx.Package.TypeDefinitionUnderlyingTypes == nil {
			ctx.Package.TypeDefinitionUnderlyingTypes = make(map[string]types.Type)
		}
		if ctx.Package.TypeAliases == nil {
			ctx.Package.TypeAliases = make(map[string]bool)
		}
		if ctx.Package.TypeModuleNames == nil {
			ctx.Package.TypeModuleNames = make(map[string]string)
		}
		if ctx.Package.FunctionTypeAliases == nil {
			ctx.Package.FunctionTypeAliases = make(map[string]bool)
		}
		if ctx.Package.FunctionTypeAliasBoxTypes == nil {
			ctx.Package.FunctionTypeAliasBoxTypes = make(map[string]string)
		}
		if ctx.Package.MapKeyStructTypes == nil {
			ctx.Package.MapKeyStructTypes = make(map[string]bool)
		}
		if ctx.Package.PackageConstants == nil {
			ctx.Package.PackageConstants = make(map[string]string)
		}
		if ctx.Package.PackageConstantTypeNames == nil {
			ctx.Package.PackageConstantTypeNames = make(map[string]string)
		}
		if ctx.Package.GoPackageImports == nil {
			ctx.Package.GoPackageImports = make(map[string]string)
		}
		if ctx.Package.ExternalPackages == nil {
			ctx.Package.ExternalPackages = make(map[string]bool)
		}
		if ctx.Package.StructDefs == nil {
			ctx.Package.StructDefs = make(map[string]*StructDef)
		}
		if ctx.Package.EmbeddedFields == nil {
			ctx.Package.EmbeddedFields = make(map[string]map[string]string)
		}
		if ctx.Package.AnonymousStructs == nil {
			ctx.Package.AnonymousStructs = make(map[string]*ast.StructType)
		}
		if ctx.Package.AnonymousStructTypeMap == nil {
			ctx.Package.AnonymousStructTypeMap = make(map[string]string)
		}
		if ctx.Package.AnonymousStructModuleNames == nil {
			ctx.Package.AnonymousStructModuleNames = make(map[string]string)
		}
		if ctx.Package.AnonymousStructAliases == nil {
			ctx.Package.AnonymousStructAliases = make(map[string]string)
		}
		if ctx.Package.ImportedInterfaceImpls == nil {
			ctx.Package.ImportedInterfaceImpls = make(map[string]map[string]*types.Interface)
		}
		if ctx.Package.ImportedPointerInterfaceImpls == nil {
			ctx.Package.ImportedPointerInterfaceImpls = make(map[string]map[string]*types.Interface)
		}
		if ctx.Package.ExternalLocalInterfaceImpls == nil {
			ctx.Package.ExternalLocalInterfaceImpls = make(map[string]map[string]externalLocalInterfaceImpl)
		}
		if ctx.Package.ExternalTypeStubs == nil {
			ctx.Package.ExternalTypeStubs = make(map[string]bool)
		}
		if ctx.Package.ExternalTypeStubInterfaces == nil {
			ctx.Package.ExternalTypeStubInterfaces = make(map[string]bool)
		}
		if ctx.Package.ExternalTypeStubIntegerTypes == nil {
			ctx.Package.ExternalTypeStubIntegerTypes = make(map[string]string)
		}
		if ctx.Package.ExternalTypeStubTupleTypes == nil {
			ctx.Package.ExternalTypeStubTupleTypes = make(map[string]string)
		}
		if ctx.Package.ExternalTypeStubFields == nil {
			ctx.Package.ExternalTypeStubFields = make(map[string]map[string]string)
		}
		if ctx.Package.ExternalTypeStubMethods == nil {
			ctx.Package.ExternalTypeStubMethods = make(map[string]map[string]externalTypeStubMethod)
		}
		if ctx.Package.ExternalTypeStubConversions == nil {
			ctx.Package.ExternalTypeStubConversions = make(map[string]map[string]bool)
		}
		if ctx.Package.ExternalPackageStubs == nil {
			ctx.Package.ExternalPackageStubs = make(map[string]*externalPackageStub)
		}
		if ctx.Package.Helpers == nil {
			ctx.Package.Helpers = &HelperTracker{}
		}
	}
	if ctx.File != nil {
		if ctx.File.Imports == nil {
			ctx.File.Imports = NewImportTracker()
		}
		if ctx.File.Helpers == nil {
			ctx.File.Helpers = &HelperTracker{}
		}
		if ctx.File.RangeLoopVars == nil {
			ctx.File.RangeLoopVars = make(map[string]string)
		}
		if ctx.File.RangeLoopVarGoTypes == nil {
			ctx.File.RangeLoopVarGoTypes = make(map[string]types.Type)
		}
		if ctx.File.LocalRangeElemRustTypes == nil {
			ctx.File.LocalRangeElemRustTypes = make(map[string]string)
		}
		if ctx.File.LocalCollectionKinds == nil {
			ctx.File.LocalCollectionKinds = make(map[string]string)
		}
		if ctx.File.LocalMapKeyRustTypes == nil {
			ctx.File.LocalMapKeyRustTypes = make(map[string]string)
		}
		if ctx.File.LocalMapValueRustTypes == nil {
			ctx.File.LocalMapValueRustTypes = make(map[string]string)
		}
		if ctx.File.LocalMapValueKeepHandle == nil {
			ctx.File.LocalMapValueKeepHandle = make(map[string]bool)
		}
		if ctx.File.LocalZeroMapVars == nil {
			ctx.File.LocalZeroMapVars = make(map[string]bool)
		}
		if ctx.File.LocalConstants == nil {
			ctx.File.LocalConstants = make(map[string]string)
		}
		if ctx.File.LocalInterfaces == nil {
			ctx.File.LocalInterfaces = make(map[string]bool)
		}
		if ctx.File.ExternalTypeStubs == nil {
			ctx.File.ExternalTypeStubs = make(map[string]bool)
		}
		if ctx.File.ExternalTypeStubInterfaces == nil {
			ctx.File.ExternalTypeStubInterfaces = make(map[string]bool)
		}
		if ctx.File.ExternalTypeStubIntegerTypes == nil {
			ctx.File.ExternalTypeStubIntegerTypes = make(map[string]string)
		}
		if ctx.File.ExternalTypeStubTupleTypes == nil {
			ctx.File.ExternalTypeStubTupleTypes = make(map[string]string)
		}
		if ctx.File.ExternalTypeStubFields == nil {
			ctx.File.ExternalTypeStubFields = make(map[string]map[string]string)
		}
		if ctx.File.ExternalTypeStubMethods == nil {
			ctx.File.ExternalTypeStubMethods = make(map[string]map[string]externalTypeStubMethod)
		}
		if ctx.File.ExternalTypeStubConversions == nil {
			ctx.File.ExternalTypeStubConversions = make(map[string]map[string]bool)
		}
		if ctx.File.ExternalPackageStubs == nil {
			ctx.File.ExternalPackageStubs = make(map[string]*externalPackageStub)
		}
		if ctx.File.LabeledLoopPost == nil {
			ctx.File.LabeledLoopPost = make(map[string]ast.Stmt)
		}
		ctx.Imports = ctx.File.Imports
		ctx.Helpers = ctx.File.Helpers
	}
}

func (ctx *TranspileContext) captureCompatibilityState() {
	if ctx.Session != nil {
		ctx.Session.TypeInfo = currentTypeInfo
		if ctx.PackageMapping != nil {
			ctx.Session.PackageMapping = ctx.PackageMapping
		}
	}
	if ctx.Package != nil {
		ctx.Package.FunctionSignatures = functionSignatures
		ctx.Package.FunctionNameOverrides = packageFunctionNameOverrides
		ctx.Package.GlobalNameOverrides = packageGlobalNameOverrides
		ctx.Package.MethodNameOverrides = packageMethodNameOverrides
		ctx.Package.ErrorImplTypes = errorImplTypes
		ctx.Package.StringerImplTypes = stringerImplTypes
		ctx.Package.InterfaceTypes = interfaceTypes
		ctx.Package.TypeDefinitions = typeDefinitions
		ctx.Package.TypeDefinitionUnderlyingTypes = typeDefinitionUnderlyingTypes
		ctx.Package.TypeAliases = typeAliases
		if ctx.Package.TypeModuleNames == nil {
			ctx.Package.TypeModuleNames = make(map[string]string)
		}
		ctx.Package.FunctionTypeAliases = functionTypeAliases
		ctx.Package.FunctionTypeAliasBoxTypes = functionTypeAliasBoxTypes
		if ctx.Package.MapKeyStructTypes == nil {
			ctx.Package.MapKeyStructTypes = make(map[string]bool)
		}
		if ctx.Package.AnonymousStructAliases == nil {
			ctx.Package.AnonymousStructAliases = make(map[string]string)
		}
		ctx.Package.PackageConstants = packageConstants
		ctx.Package.PackageConstantTypeNames = packageConstantTypeNames
		ctx.Package.PackageGlobalGoPtrElemRust = packageGlobalGoPtrElemRust
		ctx.Package.GoPackageImports = goPackageImports
		ctx.Package.ExternalPackages = externalPackages
		ctx.Package.StructDefs = structDefs
		ctx.Package.EmbeddedFields = embeddedFields
		ctx.Package.AnonymousStructCounter = anonymousStructCounter
		ctx.Package.AnonymousStructs = anonymousStructs
		ctx.Package.AnonymousStructTypeMap = anonymousStructTypeMap
		ctx.Package.AnonymousStructModuleNames = anonymousStructModuleNames
		ctx.Package.AnonymousStructAliases = anonymousStructAliases
	}
	if ctx.File != nil {
		ctx.File.Imports = ctx.Imports
		ctx.File.Helpers = ctx.Helpers
		ctx.File.StatementPreprocessor = statementPreprocessor
		ctx.File.RangeLoopVars = rangeLoopVars
		ctx.File.RangeLoopVarGoTypes = rangeLoopVarGoTypes
		ctx.File.LocalRangeElemRustTypes = localRangeElemRustTypes
		ctx.File.LocalCollectionKinds = localCollectionKinds
		ctx.File.LocalMapKeyRustTypes = localMapKeyRustTypes
		ctx.File.LocalMapValueRustTypes = localMapValueRustTypes
		ctx.File.LocalMapValueKeepHandle = localMapValueKeepHandle
		ctx.File.LocalZeroMapVars = localZeroMapVars
		ctx.File.LocalConstants = localConstants
		ctx.File.LocalInterfaces = localInterfaces
		ctx.File.CurrentReceiver = currentReceiver
		ctx.File.CurrentReceiverType = currentReceiverType
		ctx.File.CurrentReceiverRustAlias = currentReceiverRustAlias
		ctx.File.CurrentReceiverAliasIsHandle = currentReceiverRustAliasIsPointerHandle
		ctx.File.CurrentTypeMethods = currentTypeMethods
		ctx.File.CurrentFunctionHasDefer = currentFunctionHasDefer
		ctx.File.CurrentCaptureRenames = currentCaptureRenames
		ctx.File.ExternalTypeStubs = externalTypeStubs
		ctx.File.ExternalTypeStubInterfaces = externalTypeStubInterfaces
		ctx.File.ExternalTypeStubIntegerTypes = externalTypeStubIntegerTypes
		ctx.File.ExternalTypeStubTupleTypes = externalTypeStubTupleTypes
		ctx.File.ExternalTypeStubFields = externalTypeStubFields
		ctx.File.ExternalTypeStubMethods = externalTypeStubMethods
		ctx.File.ExternalTypeStubConversions = externalTypeStubConversions
		ctx.File.ExternalPackageStubs = externalPackageStubs
		ctx.File.PendingLoopLabel = pendingLoopLabel
		ctx.File.BreakTargetStack = breakTargetStack
		ctx.File.SwitchBreakLabelCounter = switchBreakLabelCounter
		ctx.File.HasInitFunction = hasInitFunction
		ctx.File.LabeledLoopPost = labeledLoopPost
		ctx.File.ForPostStack = forPostStack
	}
}

func (ctx *TranspileContext) applyCompatibilityState() {
	if ctx.Session != nil {
		currentTypeInfo = ctx.Session.TypeInfo
		if ctx.PackageMapping == nil {
			ctx.PackageMapping = ctx.Session.PackageMapping
		}
	}
	if ctx.Package != nil {
		functionSignatures = ctx.Package.FunctionSignatures
		packageFunctionNameOverrides = ctx.Package.FunctionNameOverrides
		packageGlobalNameOverrides = ctx.Package.GlobalNameOverrides
		packageMethodNameOverrides = ctx.Package.MethodNameOverrides
		errorImplTypes = ctx.Package.ErrorImplTypes
		stringerImplTypes = ctx.Package.StringerImplTypes
		interfaceTypes = ctx.Package.InterfaceTypes
		typeDefinitions = ctx.Package.TypeDefinitions
		typeDefinitionUnderlyingTypes = ctx.Package.TypeDefinitionUnderlyingTypes
		typeAliases = ctx.Package.TypeAliases
		functionTypeAliases = ctx.Package.FunctionTypeAliases
		functionTypeAliasBoxTypes = ctx.Package.FunctionTypeAliasBoxTypes
		packageConstants = ctx.Package.PackageConstants
		packageConstantTypeNames = ctx.Package.PackageConstantTypeNames
		packageGlobalGoPtrElemRust = ctx.Package.PackageGlobalGoPtrElemRust
		goPackageImports = ctx.Package.GoPackageImports
		externalPackages = ctx.Package.ExternalPackages
		structDefs = ctx.Package.StructDefs
		embeddedFields = ctx.Package.EmbeddedFields
		anonymousStructCounter = ctx.Package.AnonymousStructCounter
		anonymousStructs = ctx.Package.AnonymousStructs
		anonymousStructTypeMap = ctx.Package.AnonymousStructTypeMap
		anonymousStructModuleNames = ctx.Package.AnonymousStructModuleNames
		anonymousStructAliases = ctx.Package.AnonymousStructAliases
	}
	if ctx.File != nil {
		ctx.Imports = ctx.File.Imports
		ctx.Helpers = ctx.File.Helpers
		statementPreprocessor = ctx.File.StatementPreprocessor
		rangeLoopVars = ctx.File.RangeLoopVars
		rangeLoopVarGoTypes = ctx.File.RangeLoopVarGoTypes
		localRangeElemRustTypes = ctx.File.LocalRangeElemRustTypes
		localCollectionKinds = ctx.File.LocalCollectionKinds
		localMapKeyRustTypes = ctx.File.LocalMapKeyRustTypes
		localMapValueRustTypes = ctx.File.LocalMapValueRustTypes
		localMapValueKeepHandle = ctx.File.LocalMapValueKeepHandle
		localZeroMapVars = ctx.File.LocalZeroMapVars
		localConstants = ctx.File.LocalConstants
		localInterfaces = ctx.File.LocalInterfaces
		currentReceiver = ctx.File.CurrentReceiver
		currentReceiverType = ctx.File.CurrentReceiverType
		currentReceiverRustAlias = ctx.File.CurrentReceiverRustAlias
		currentReceiverRustAliasIsPointerHandle = ctx.File.CurrentReceiverAliasIsHandle
		currentTypeMethods = ctx.File.CurrentTypeMethods
		if currentTypeMethods == nil {
			currentTypeMethods = []*ast.FuncDecl{}
		}
		currentFunctionHasDefer = ctx.File.CurrentFunctionHasDefer
		currentCaptureRenames = ctx.File.CurrentCaptureRenames
		externalTypeStubs = ctx.File.ExternalTypeStubs
		externalTypeStubInterfaces = ctx.File.ExternalTypeStubInterfaces
		externalTypeStubIntegerTypes = ctx.File.ExternalTypeStubIntegerTypes
		externalTypeStubTupleTypes = ctx.File.ExternalTypeStubTupleTypes
		externalTypeStubFields = ctx.File.ExternalTypeStubFields
		externalTypeStubMethods = ctx.File.ExternalTypeStubMethods
		externalTypeStubConversions = ctx.File.ExternalTypeStubConversions
		externalPackageStubs = ctx.File.ExternalPackageStubs
		pendingLoopLabel = ctx.File.PendingLoopLabel
		breakTargetStack = ctx.File.BreakTargetStack
		switchBreakLabelCounter = ctx.File.SwitchBreakLabelCounter
		hasInitFunction = ctx.File.HasInitFunction
		labeledLoopPost = ctx.File.LabeledLoopPost
		forPostStack = ctx.File.ForPostStack
	}
}

// TrackImport adds an import to the current context if available
func TrackImport(importName string) {
	if currentContext != nil && currentContext.Imports != nil {
		currentContext.Imports.Add(importName)
	}
	// A slice or map of complex numbers prints them as fmt does.
	if importName == "num::Complex" {
		if helpers := activeHelperTracker(); helpers != nil {
			helpers.needsGoComplexDisplay = true
		}
	}
}

func activeHelperTracker() *HelperTracker {
	if currentContext == nil {
		return nil
	}
	if currentContext.UsePackageHelpers && currentContext.Package != nil {
		if currentContext.Package.Helpers == nil {
			currentContext.Package.Helpers = &HelperTracker{}
		}
		return currentContext.Package.Helpers
	}
	return currentContext.Helpers
}

func markSharedStdlibHelper(update func(*HelperTracker)) {
	if currentContext == nil || !currentContext.UsePackageExternalStubs || currentContext.Package == nil {
		return
	}
	if currentContext.Package.Helpers == nil {
		currentContext.Package.Helpers = &HelperTracker{}
	}
	update(currentContext.Package.Helpers)
}

// NeedFormatMap marks that we need the format_map helper
func NeedFormatMap() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsFormatMap = true
	}
}

// NeedFormatSlice marks that we need the format_slice helper
func NeedFormatSlice() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsFormatSlice = true
	}
}

func NeedFormatSliceWrappedValues() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsFormatSlice = true
		helpers.needsFormatSliceWrappedValues = true
	}
}

func NeedFormatSliceWrappedStringer() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsFormatSlice = true
		helpers.needsFormatSliceWrappedStringer = true
	}
}

// NeedFormatNestedSlice marks that we need the format_nested_slice helper
func NeedFormatNestedSlice() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsFormatSlice = true
		helpers.needsFormatNestedSlice = true
	}
}

// NeedFormatNestedSliceWrapped marks that we need the format_nested_slice_wrapped
// helper (a nested slice whose innermost elements are wrapped handles, e.g.
// [][]*T). It depends on format_slice_wrapped_values for the inner row.
func NeedFormatNestedSliceWrapped() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsFormatSlice = true
		helpers.needsFormatSliceWrappedValues = true
		helpers.needsFormatNestedSliceWrapped = true
	}
}

// NeedFormatNestedPointerSlice marks that we need the
// format_nested_pointer_slice helper (an outer sequence whose elements are
// pointers to inner sequences of raw Display values, e.g. []*[N]T).
func NeedFormatNestedPointerSlice() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsFormatSlice = true
		helpers.needsFormatNestedPointerSlice = true
	}
}

// NeedFormatNestedPointerSliceWrapped marks that we need the
// format_nested_pointer_slice_wrapped helper (an outer sequence whose elements
// are pointers to inner sequences of wrapped pointer handles, e.g. []*[N]*T).
func NeedFormatNestedPointerSliceWrapped() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsFormatSlice = true
		helpers.needsFormatSliceWrappedValues = true
		helpers.needsFormatNestedPointerSliceWrapped = true
	}
}

// NeedFormatAny marks that we need the format_any helper
func NeedFormatAny() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsFormatAny = true
		// Also track the Any import that the helper will need
		TrackImport("Any")
	}
	if packageFormatsWithPlusV() {
		// format_any prints a struct with its field names under %+v.
		NeedFormatPlusFlag()
	}
	if programAnyRuntimeOpsEnabled() {
		NeedGoAnyRuntimeOps()
	}
}

// NeedFormatPlusFlag marks that the program sets or reads go_format_plus,
// the flag %+v sets while it prints what an interface holds (#330). The
// flag is one for every crate: with a shared stub crate it lives there.
func NeedFormatPlusFlag() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsFormatPlusFlag = true
	}
	markSharedStdlibHelper(func(helpers *HelperTracker) {
		helpers.needsFormatPlusFlag = true
	})
}

// NeedFormatHiddenFlag marks that the program sets or reads go_format_hidden,
// the flag a struct's Display sets while it prints a field fmt can't call
// methods through (#388). Like the %+v flag it is one for every crate.
func NeedFormatHiddenFlag() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsFormatHiddenFlag = true
	}
	markSharedStdlibHelper(func(helpers *HelperTracker) {
		helpers.needsFormatHiddenFlag = true
	})
}

// NeedFormatAnyNested marks that a value held inside another one is printed,
// which goes through format_any_nested.
func NeedFormatAnyNested() {
	NeedFormatAny()
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsFormatAnyNested = true
	}
}

// NeedAnyEq marks that we need the go_any_eq helper.
func NeedAnyEq() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsAnyEq = true
		TrackImport("Any")
	}
}

// NeedAnyClone marks that we need the go_any_clone helper.
func NeedAnyClone() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsAnyClone = true
		TrackImport("Any")
	}
	if programAnyRuntimeOpsEnabled() {
		NeedGoAnyRuntimeOps()
	}
}

// NeedGoAnyRuntimeOps marks the erased operation registry used when a value
// declared in one generated crate is formatted, copied, named, or asserted in
// another. The registry lives in the shared helper crate, so it never needs a
// reverse dependency on the crate that declares the concrete type.
func NeedGoAnyRuntimeOps() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsGoAnyRuntimeOps = true
		TrackImport("Any")
	}
	markSharedStdlibHelper(func(helpers *HelperTracker) {
		helpers.needsGoAnyRuntimeOps = true
	})
}

// NeedAnyHandleCopy marks that we need go_any_handle_copy and go_any_store,
// which give an interface{} variable Go's copy of a value.
func NeedAnyHandleCopy() {
	NeedAnyClone()
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsAnyHandleCopy = true
	}
}

// NeedPanicRecover marks that panic/defer/recover runtime helpers are needed.
func NeedPanicRecover() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsPanicRecover = true
		TrackImport("Any")
		TrackImport("RefCell")
		trackWrapperImports()
	}
	// With a shared stub crate, the slot a panic's value is kept in is
	// there, once for every crate of the program.
	markSharedStdlibHelper(func(helpers *HelperTracker) {
		helpers.needsGoPanicValueSlot = true
	})
}

// NeedPanicExit marks that main installs the panic hook that ends the
// program with Go's message and exit status.
func NeedPanicExit() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsPanicExit = true
		TrackImport("Any")
	}
}

// NeedGoWriteBack marks that a call writes cell values back into the
// elements it was handed pointers to, from a guard.
func NeedGoWriteBack() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsGoWriteBack = true
	}
}

// NeedReceiverHandles marks that a method takes the handle it was called
// on from a hint its call site records (receiver_handle.go).
func NeedReceiverHandles() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsReceiverHandles = true
		TrackImport("Any")
		trackWrapperImports()
	}
	markSharedStdlibHelper(func(helpers *HelperTracker) {
		helpers.needsReceiverHandles = true
	})
}

// NeedGoPointerError marks that an error assertion must keep a concrete
// pointer handle live instead of snapshotting its current pointee.
func NeedGoPointerError() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsGoPointerError = true
		trackWrapperImports()
		TrackImport("Error")
	}
}

// NeedGoValueClone marks that we need the GoValueClone helper trait.
func NeedGoValueClone() {
	NeedAnyClone()
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsGoValueClone = true
	}
	markSharedStdlibHelper(func(helpers *HelperTracker) {
		helpers.needsGoValueClone = true
		helpers.needsAnyClone = true
	})
}

func NeedGoTypeParamFieldClone() {
	NeedGoValueClone()
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsGoTypeParamFieldClone = true
	}
	markSharedStdlibHelper(func(helpers *HelperTracker) {
		helpers.needsGoTypeParamFieldClone = true
	})
}

// NeedGoComparable marks that we need the GoComparable helper trait.
func NeedGoComparable() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsGoComparable = true
		TrackImport("Any")
	}
	markSharedStdlibHelper(func(helpers *HelperTracker) {
		helpers.needsGoComparable = true
	})
}

func NeedGoConstStrEq() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsGoConstStrEq = true
	}
}

func NeedGoAnyTypeMetadata() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsGoAnyTypeMetadata = true
		TrackImport("Any")
	}
	markSharedStdlibHelper(func(helpers *HelperTracker) {
		helpers.needsGoAnyTypeMetadata = true
	})
}

func NeedEmbeddedOwnerRegistry() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsEmbeddedOwnerRegistry = true
		TrackImport("Any")
		trackWrapperImports()
	}
	markSharedStdlibHelper(func(helpers *HelperTracker) {
		helpers.needsEmbeddedOwnerRegistry = true
	})
}

// RegisterGoTypeName records what Go calls typ for %T, without the clone
// and format arms RegisterAnyCloneType also adds.
func RegisterGoTypeName(typ types.Type) {
	rustType, ok := anyCloneRustType(typ)
	if !ok {
		return
	}
	goName, ok := goDynamicTypeName(typ)
	if !ok {
		return
	}
	registerGoTypeNameForRustType(rustType, goName)
}

// registerGoTypeNameForRustType records that a value of rustType is what Go
// calls goName for %T.
func registerGoTypeNameForRustType(rustType, goName string) {
	if helpers := activeHelperTracker(); helpers != nil {
		if helpers.anyTypeNames == nil {
			helpers.anyTypeNames = make(map[string]string)
		}
		if existing, seen := helpers.anyTypeNames[rustType]; !seen || goName < existing {
			helpers.anyTypeNames[rustType] = goName
		}
	}
}

// registerAnyCloneTypeOfExpr records the type of expr, a value about to be
// boxed into an empty interface, for the any helpers. A literal of an
// anonymous struct type, struct{ A int }{2}, names its struct only when it
// is written, which is after this; it is named first so the helpers can
// copy and print it.
func registerAnyCloneTypeOfExpr(typeInfo *TypeInfo, expr ast.Expr) {
	if lit, ok := unwrapParens(expr).(*ast.CompositeLit); ok {
		if st, ok := lit.Type.(*ast.StructType); ok {
			generateAnonymousStructType(st)
		}
	}
	RegisterAnyCloneType(typeInfo.GetType(expr))
}

func RegisterAnyCloneType(typ types.Type) {
	registerAnyChanKeyType(typ)
	if array, ok := types.Unalias(typ).(*types.Array); ok && isEmptyInterfaceType(array.Elem()) {
		RegisterAnyArrayOfAnyPayload(array.Len())
		return
	}
	rustType, ok := anyCloneRustType(typ)
	if !ok {
		return
	}
	if helpers := activeHelperTracker(); helpers != nil {
		if helpers.anyCloneTypes == nil {
			helpers.anyCloneTypes = make(map[string]bool)
		}
		helpers.anyCloneTypes[rustType] = true
		registerAnyEqType(helpers, rustType, typ)
		arm, hasArm := anyFormatArmForType(typ)
		if hasArm {
			if helpers.anyFormatArms == nil {
				helpers.anyFormatArms = make(map[string]anyFormatArm)
			}
			helpers.anyFormatArms[rustType] = arm
			if strings.Contains(arm.expr, "format_any_map(") {
				NeedFormatAnyMap()
			}
		}
		// The same payload type is what %T sees when the value comes back out
		// of the interface, so record what Go calls it.
		goName, hasName := goDynamicTypeName(typ)
		if _, isStruct := types.Unalias(typ).(*types.Struct); isStruct && !hasName {
			// An anonymous struct's Rust struct belongs to this package's
			// helpers alone (it is never shared, see
			// anyPayloadGoTypeIsShareable), so its spelled-out name cannot
			// meet another package's struct of the same Rust name here.
			goName, hasName = goStaticTypeName(typ)
		}
		if hasName && !types.Comparable(typ) {
			// A map[any] key of it panics with its name (#440).
			if helpers.anyUnhashableTypes == nil {
				helpers.anyUnhashableTypes = make(map[string]string)
			}
			helpers.anyUnhashableTypes[rustType] = goName
		}
		if hasName {
			if helpers.anyTypeNames == nil {
				helpers.anyTypeNames = make(map[string]string)
			}
			if existing, seen := helpers.anyTypeNames[rustType]; !seen || goName < existing {
				helpers.anyTypeNames[rustType] = goName
			}
		}
		// Another package of the program may be the one that prints or
		// copies this value.
		if anyPayloadGoTypeIsShareable(typ) {
			if !hasName {
				goName = ""
			}
			recordProgramAnyCase(rustType, arm, hasArm, goName)
			recordProgramAnyEqType(rustType, anyPayloadEqKind(typ))
			if !types.Comparable(typ) {
				recordProgramAnyUnhashableType(rustType, goName)
			}
		}
	}
}

// RegisterAnySliceOfAnyPayload records that the program boxes a []any into
// an empty interface, as the owned Vec of its boxed elements that
// writeAnySliceCloneValueBox writes. format_any prints it as fmt prints the
// slice, each element as a value inside it, and go_any_try_clone copies it
// element by element, since a Box<dyn Any> has no Clone.
func RegisterAnySliceOfAnyPayload() {
	helpers := activeHelperTracker()
	if helpers == nil {
		return
	}
	NeedFormatAnyNested()
	rustType := "Vec<" + rustAnyTraitObject() + ">"
	if helpers.anyCloneTypes == nil {
		helpers.anyCloneTypes = make(map[string]bool)
	}
	helpers.anyCloneTypes[rustType] = true
	if helpers.anyFormatArms == nil {
		helpers.anyFormatArms = make(map[string]anyFormatArm)
	}
	arm := anyFormatArm{expr: `format!("[{}]", v.iter().map(|__e| format_any_nested(__e.as_ref())).collect::<Vec<_>>().join(" "))`}
	helpers.anyFormatArms[rustType] = arm
	if helpers.anyTypeNames == nil {
		helpers.anyTypeNames = make(map[string]string)
	}
	helpers.anyTypeNames[rustType] = "[]interface {}"
	// A map[any] key of it panics with its name, as one of any other slice
	// does.
	if helpers.anyUnhashableTypes == nil {
		helpers.anyUnhashableTypes = make(map[string]string)
	}
	helpers.anyUnhashableTypes[rustType] = "[]interface {}"
	// Another package of the program may be the one that prints, copies or
	// keys a map with the slice.
	recordProgramAnyCase(rustType, arm, true, "[]interface {}")
	recordProgramAnyUnhashableType(rustType, "[]interface {}")
}

// RegisterAnyArrayOfAnyPayload records that the program boxes an [n]any
// into an empty interface, as the Rust array of its boxed elements.
// format_any prints it as fmt prints the array, go_any_try_clone copies it
// element by element, since a Box<dyn Any> has no Clone, and two of them are
// equal when their elements are (#616).
func RegisterAnyArrayOfAnyPayload(n int64) {
	helpers := activeHelperTracker()
	if helpers == nil {
		return
	}
	NeedAnyClone()
	NeedFormatAnyNested()
	// A nil element is a GoNilAny, which the elements' comparison names.
	NeedGoNilAny()
	rustType := "[" + rustAnyTraitObject() + "; " + strconv.FormatInt(n, 10) + "]"
	goName := "[" + strconv.FormatInt(n, 10) + "]interface {}"
	if helpers.anyCloneTypes == nil {
		helpers.anyCloneTypes = make(map[string]bool)
	}
	helpers.anyCloneTypes[rustType] = true
	if helpers.anyFormatArms == nil {
		helpers.anyFormatArms = make(map[string]anyFormatArm)
	}
	arm := anyFormatArm{expr: `format!("[{}]", v.iter().map(|__e| format_any_nested(__e.as_ref())).collect::<Vec<_>>().join(" "))`}
	helpers.anyFormatArms[rustType] = arm
	if helpers.anyTypeNames == nil {
		helpers.anyTypeNames = make(map[string]string)
	}
	helpers.anyTypeNames[rustType] = goName
	if helpers.anyEqTypes == nil {
		helpers.anyEqTypes = make(map[string]string)
	}
	helpers.anyEqTypes[rustType] = "any-array"
	recordProgramAnyCase(rustType, arm, true, goName)
	recordProgramAnyEqType(rustType, "any-array")
}

// RegisterOpaqueErrorAnyPayload records that the program boxes an error
// handle into an empty interface, which is how an error travels when its
// dynamic type cannot be named (see writeOpaqueGoErrorAnyBox). The handle is
// copied by cloning it, and printed by asking the error for its message at
// the moment it is printed.
func RegisterOpaqueErrorAnyPayload() {
	helpers := activeHelperTracker()
	if helpers == nil {
		return
	}
	rustType := rustGoErrorHandleType()
	if helpers.anyCloneTypes == nil {
		helpers.anyCloneTypes = make(map[string]bool)
	}
	helpers.anyCloneTypes[rustType] = true
	if helpers.anyFormatArms == nil {
		helpers.anyFormatArms = make(map[string]anyFormatArm)
	}
	var expr strings.Builder
	expr.WriteString("match (*v")
	WriteBorrowMethod(&expr, false)
	expr.WriteString(`).as_ref() { Some(__err) => format!("{}", __err), None => "<nil>".to_string() }`)
	arm := anyFormatArm{expr: expr.String(), text: true}
	helpers.anyFormatArms[rustType] = arm
	// The handle is the same type in every package, so the package that
	// receives the error can carry the same cases.
	recordProgramAnyCase(rustType, arm, true, "")
}

// functionLocalStructRustType reports whether named is declared in a
// function, and gives the anonymous struct a function-local struct type is
// written as (#325), or "" for a function-local type of another kind.
func functionLocalStructRustType(named *types.Named) (string, bool) {
	obj := named.Obj()
	if obj == nil || obj.Pkg() == nil || obj.Parent() == nil || obj.Parent() == obj.Pkg().Scope() {
		return "", false
	}
	if args := named.TypeArgs(); args != nil && args.Len() > 0 {
		return "", true
	}
	st, ok := named.Underlying().(*types.Struct)
	if !ok {
		return "", true
	}
	anonymous, ok := anonymousStructRustType(st)
	if !ok {
		return "", true
	}
	return anonymous, true
}

var localScalarTypeNameCounts = map[*types.Info]map[string]int{}

// isLocalScalarNewtype reports whether obj is a defined basic type declared
// in a function, type Count int in main. It is a newtype, as a
// package-level one is: written at the top level when it is hoisted, and
// in its function otherwise.
func isLocalScalarNewtype(obj types.Object) bool {
	typeName, ok := obj.(*types.TypeName)
	if !ok || typeName.IsAlias() || typeName.Pkg() == nil || typeName.Parent() == nil || typeName.Parent() == typeName.Pkg().Scope() {
		return false
	}
	named, ok := typeName.Type().(*types.Named)
	if !ok || named.TypeParams().Len() > 0 {
		return false
	}
	basic, ok := named.Underlying().(*types.Basic)
	return ok && basic.Kind() != types.UnsafePointer && basic.Info()&types.IsUntyped == 0
}

// isLocalHoistedNewtype reports whether obj is a type declared in a
// function that is declared at the top level, as a package-level one is,
// where the helpers can name it: a defined basic type (isLocalScalarNewtype)
// or a defined slice, array or map type that names no other function-local
// type (#519).
func isLocalHoistedNewtype(obj types.Object) bool {
	return isLocalScalarNewtype(obj) || isLocalCollectionNewtype(obj)
}

// isLocalCollectionNewtype reports whether obj is a defined slice, array or
// map type declared in a function, type names []string in main, whose
// declaration names no type of a function, so it means the same at the top
// level. type rows []row with row declared beside it stays in the function.
func isLocalCollectionNewtype(obj types.Object) bool {
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.info == nil || obj == nil || obj.Pkg() != typeInfo.pkg {
		return false
	}
	return isLocalCollectionNewtypeIn(obj, typeInfo.info)
}

// isLocalCollectionNewtypeIn is isLocalCollectionNewtype for a type of the
// package info describes.
func isLocalCollectionNewtypeIn(obj types.Object, info *types.Info) bool {
	typeName, ok := obj.(*types.TypeName)
	if !ok || typeName.IsAlias() || typeName.Pkg() == nil || typeName.Parent() == nil || typeName.Parent() == typeName.Pkg().Scope() {
		return false
	}
	if typeDeclarationStartsWithLocalTypeName(typeName, info) {
		return false
	}
	named, ok := typeName.Type().(*types.Named)
	if !ok || named.TypeParams().Len() > 0 {
		return false
	}
	switch named.Underlying().(type) {
	case *types.Slice, *types.Array, *types.Map:
	default:
		return false
	}
	if typeMentionsTypeParam(named.Underlying()) {
		return false
	}
	return !typeNamesFunctionLocalType(named.Underlying(), map[types.Type]bool{})
}

// typeNameUsesByInfo holds, for each types.Info, its uses of type names in
// source order.
var typeNameUsesByInfo = map[*types.Info][]typeNameUse{}

type typeNameUse struct {
	pos token.Pos
	obj *types.TypeName
}

// typeDeclarationStartsWithLocalTypeName reports whether typeName is
// declared as a type or an alias declared in a function, as type numbers
// base is with type base = []int beside it. go/types gives numbers the type
// base stands for and keeps no trace of base, which the declaration is
// still written with. Such a name is the first type name used after the
// declared one, and its type has numbers' underlying type. A type name
// inside the declaration, []row, is in the type go/types gives, which
// typeNamesFunctionLocalType looks at.
func typeDeclarationStartsWithLocalTypeName(typeName *types.TypeName, info *types.Info) bool {
	if info == nil {
		return false
	}
	uses, ok := typeNameUsesByInfo[info]
	if !ok {
		for ident, obj := range info.Uses {
			if used, isTypeName := obj.(*types.TypeName); isTypeName {
				uses = append(uses, typeNameUse{ident.Pos(), used})
			}
		}
		sort.Slice(uses, func(i, j int) bool { return uses[i].pos < uses[j].pos })
		typeNameUsesByInfo[info] = uses
	}
	i := sort.Search(len(uses), func(i int) bool { return uses[i].pos > typeName.Pos() })
	if i == len(uses) {
		return false
	}
	used := uses[i].obj
	if used == typeName || used.Pkg() == nil || used.Parent() == nil || used.Parent() == used.Pkg().Scope() {
		return false
	}
	return types.Identical(used.Type().Underlying(), typeName.Type().Underlying())
}

// typeNamesFunctionLocalType reports whether typ, as written, names a type
// or an alias declared in a function. A named type of a package is not
// looked into: it is named by its own name.
func typeNamesFunctionLocalType(typ types.Type, seen map[types.Type]bool) bool {
	if typ == nil || seen[typ] {
		return false
	}
	seen[typ] = true
	isLocal := func(obj types.Object) bool {
		return obj != nil && obj.Pkg() != nil && obj.Parent() != nil && obj.Parent() != obj.Pkg().Scope()
	}
	switch t := typ.(type) {
	case *types.Alias:
		return isLocal(t.Obj()) || typeNamesFunctionLocalType(t.Rhs(), seen)
	case *types.Named:
		if isLocal(t.Obj()) {
			return true
		}
		if args := t.TypeArgs(); args != nil {
			for i := 0; i < args.Len(); i++ {
				if typeNamesFunctionLocalType(args.At(i), seen) {
					return true
				}
			}
		}
		return false
	case *types.Slice:
		return typeNamesFunctionLocalType(t.Elem(), seen)
	case *types.Array:
		return typeNamesFunctionLocalType(t.Elem(), seen)
	case *types.Map:
		return typeNamesFunctionLocalType(t.Key(), seen) || typeNamesFunctionLocalType(t.Elem(), seen)
	case *types.Pointer:
		return typeNamesFunctionLocalType(t.Elem(), seen)
	case *types.Chan:
		return typeNamesFunctionLocalType(t.Elem(), seen)
	case *types.Struct:
		for i := 0; i < t.NumFields(); i++ {
			if typeNamesFunctionLocalType(t.Field(i).Type(), seen) {
				return true
			}
		}
		return false
	case *types.Signature:
		for _, tuple := range []*types.Tuple{t.Params(), t.Results()} {
			for i := 0; i < tuple.Len(); i++ {
				if typeNamesFunctionLocalType(tuple.At(i).Type(), seen) {
					return true
				}
			}
		}
		return false
	case *types.Interface:
		for i := 0; i < t.NumEmbeddeds(); i++ {
			if typeNamesFunctionLocalType(t.EmbeddedType(i), seen) {
				return true
			}
		}
		for i := 0; i < t.NumExplicitMethods(); i++ {
			if typeNamesFunctionLocalType(t.ExplicitMethod(i).Type(), seen) {
				return true
			}
		}
		return false
	}
	return false
}

// localScalarTypeIsHoisted reports whether obj is a type declared in a
// function that is written at the top level as a newtype, as a
// package-level one is: type Count int in main (isLocalHoistedNewtype).
// Only a name no other type of the package has, in any scope, is hoisted,
// so the one top-level name stands for one go/types declaration; another is
// declared in a module of its own (localScalarTypeModuleName).
func localScalarTypeIsHoisted(obj types.Object) bool {
	if !isLocalHoistedNewtype(obj) {
		return false
	}
	typeName := obj.(*types.TypeName)
	typeInfo := GetTypeInfo()
	if typeInfo == nil {
		return false
	}
	return localTypeNameIsUnique(typeName, typeInfo.info, typeInfo.pkg)
}

// isGeneratedHelperTypeName reports whether name may be one of the types
// the runtime helpers declare at the top level: Go followed by a capital
// letter, as GoChannel and GoSlice are, or WaitGroup.
func isGeneratedHelperTypeName(name string) bool {
	if name == "WaitGroup" {
		return true
	}
	return len(name) > 2 && strings.HasPrefix(name, "Go") && name[2] >= 'A' && name[2] <= 'Z'
}

// localTypeNameIsUnique reports whether typeName, of package pkg, is the
// only type of the package with its name, in any scope, by info's
// definitions, and no package-level function, variable or constant has it.
func localTypeNameIsUnique(typeName *types.TypeName, info *types.Info, pkg *types.Package) bool {
	if info == nil || pkg == nil || pkg != typeName.Pkg() {
		return false
	}
	counts, ok := localScalarTypeNameCounts[info]
	if !ok {
		counts = map[string]int{}
		for _, def := range info.Defs {
			if def, ok := def.(*types.TypeName); ok && def.Pkg() == pkg {
				counts[def.Name()]++
			}
		}
		// A package-level function, variable or constant shares the
		// top-level namespace a hoisted tuple struct is written into, in
		// its Go spelling and a function's Rust one: such a name is the
		// package's twice.
		scope := pkg.Scope()
		for _, name := range scope.Names() {
			obj := scope.Lookup(name)
			if _, isType := obj.(*types.TypeName); isType {
				continue
			}
			counts[name]++
			if _, isFunc := obj.(*types.Func); isFunc {
				if rustName := RustFunctionName(name); rustName != name {
					counts[rustName]++
				}
			}
		}
		localScalarTypeNameCounts[info] = counts
	}
	return counts[typeName.Name()] == 1
}

var hoistedLocalScalarTypeNames = map[*types.Info]map[string]bool{}

// isHoistedLocalScalarTypeName reports whether name is the name of a
// function-local defined basic type the package hoists to the top level as
// a tuple struct, which a binding of that name must not shadow.
func isHoistedLocalScalarTypeName(name string) bool {
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.info == nil {
		return false
	}
	names, ok := hoistedLocalScalarTypeNames[typeInfo.info]
	if !ok {
		names = map[string]bool{}
		for _, def := range typeInfo.info.Defs {
			if typeName, ok := def.(*types.TypeName); ok && localScalarTypeIsHoisted(typeName) {
				names[typeName.Name()] = true
			}
		}
		hoistedLocalScalarTypeNames[typeInfo.info] = names
	}
	return names[name]
}

// localTypeNamesByPackage caches, per package, the names of the types its
// functions declare.
var localTypeNamesByPackage = map[*types.Package]map[string]bool{}

// packageLocalTypeNames returns the names of the types that the functions
// of pkg declare, from its scopes below the package scope. A package
// loaded from export data has none.
func packageLocalTypeNames(pkg *types.Package) map[string]bool {
	if names, ok := localTypeNamesByPackage[pkg]; ok {
		return names
	}
	names := map[string]bool{}
	var walk func(scope *types.Scope)
	walk = func(scope *types.Scope) {
		for i := 0; i < scope.NumChildren(); i++ {
			child := scope.Child(i)
			for _, name := range child.Names() {
				typeName, ok := child.Lookup(name).(*types.TypeName)
				if !ok {
					continue
				}
				if _, isTypeParam := typeName.Type().(*types.TypeParam); isTypeParam {
					continue
				}
				names[name] = true
			}
			walk(child)
		}
	}
	walk(pkg.Scope())
	localTypeNamesByPackage[pkg] = names
	return names
}

// RegisterAnyEqType records that the program boxes a value of Go type typ
// into an interface, so go_any_values_eq can compare two of them (#423).
func RegisterAnyEqType(typ types.Type) {
	helpers := activeHelperTracker()
	if helpers == nil {
		return
	}
	if rustType, ok := anyCloneRustType(typ); ok {
		registerAnyEqType(helpers, rustType, typ)
		return
	}
	// The box holds the channel itself.
	if _, ok := types.Unalias(typ).Underlying().(*types.Chan); ok && !typeMentionsTypeParam(typ) {
		registerAnyEqType(helpers, goTypesTypeToRust(typ), typ)
	}
}

func registerAnyEqType(helpers *HelperTracker, rustType string, typ types.Type) {
	kind := anyPayloadEqKind(typ)
	if kind == "" {
		return
	}
	if helpers.anyEqTypes == nil {
		helpers.anyEqTypes = make(map[string]string)
	}
	helpers.anyEqTypes[rustType] = kind
}

// anyPayloadEqKind says how two boxed values of Go type typ compare when the
// interfaces holding them are compared (#423): "pointer" by address, "value"
// with the type's Go equality, or "" when go_any_values_eq has nothing to add:
// a basic type it already compares, or a type Go cannot compare, which
// panics there as it does in Go. "pointer-address" compares a pointer to a
// type whose zero value is an empty cell by address alone.
func anyPayloadEqKind(typ types.Type) string {
	if typ == nil || typeMentionsTypeParam(typ) {
		return ""
	}
	typ = types.Unalias(typ)
	if ptr, ok := typ.(*types.Pointer); ok {
		// A pointer to a nil slice, map, interface or func variable
		// points to a cell that holds nothing, as a nil pointer does, so
		// it compares by address alone (#446).
		if structFieldHasNilZero(ptr.Elem()) {
			return "pointer-address"
		}
		return "pointer"
	}
	if _, ok := typ.Underlying().(*types.Chan); ok {
		// Two channels are equal when they are one channel, which is
		// GoChannel's PartialEq.
		return "value"
	}
	if _, ok := anyBoxedHandleRustType(typ); ok {
		return ""
	}
	switch t := typ.(type) {
	case *types.Named, *types.Array, *types.Struct:
		if types.Comparable(typ) && !types.IsInterface(typ) {
			return "value"
		}
	case *types.Basic:
		// go_any_values_eq compares the other basic types itself.
		if t.Info()&types.IsComplex != 0 {
			return "value"
		}
	}
	return ""
}

// localScalarTypeHelperRustType is the path by which the top-level helpers
// name named, a defined basic type declared in a function. It is hoisted to
// the top level of its file's module, by whose path the package helpers
// name it, in a module of its own there when another type of the package
// has its name.
func localScalarTypeHelperRustType(named *types.Named) string {
	rustType := goTypesTypeToRust(named)
	if !localScalarTypeIsHoisted(named.Obj()) {
		rustType = localScalarTypeModuleName(named.Obj()) + "::" + rustType
	}
	if ctx := GetTranspileContext(); ctx != nil && ctx.Package != nil && ctx.UsePackageHelpers {
		if moduleName := ctx.Package.LocalTypeModuleNames[named.Obj().Pos()]; moduleName != "" {
			return "crate::" + moduleName + "::" + rustType
		}
	}
	return rustType
}

func anyCloneRustType(typ types.Type) (string, bool) {
	if typ == nil {
		return "", false
	}
	typ = types.Unalias(typ)
	// Values that keep their handle in the box are cloned by cloning the
	// handle, which is what copying a Go pointer, slice, map, channel or
	// function value does.
	if handleType, ok := anyBoxedHandleRustType(typ); ok {
		if typeMentionsTypeParam(typ) {
			return "", false
		}
		if ptr, ok := typ.(*types.Pointer); ok {
			if named, ok := types.Unalias(ptr.Elem()).(*types.Named); ok {
				if isLocalHoistedNewtype(named.Obj()) {
					// &n of a function's type T is a cell of T, named
					// by its path as T is (#507).
					return goTypesWrappedRustType(localScalarTypeHelperRustType(named)), true
				}
				if qualified, ok := currentPackageHelperRustTypePath(named, goTypesTypeToRust(named)); ok {
					return goTypesWrappedRustType(qualified), true
				}
			}
		}
		return handleType, true
	}
	if array, ok := typ.(*types.Array); ok && anyArrayHasCloneableScalars(array) {
		return goTypesTypeToRust(array), true
	}
	if basic, ok := typ.(*types.Basic); ok && basic.Info()&types.IsComplex != 0 {
		// The other basic types have arms of their own in the helpers.
		return goTypesTypeToRust(basic), true
	}
	if st, ok := typ.(*types.Struct); ok {
		return anonymousStructRustType(st)
	}
	named, ok := typ.(*types.Named)
	if !ok || named.Obj() == nil {
		return "", false
	}
	if _, ok := named.Underlying().(*types.Interface); ok {
		return "", false
	}
	if isLocalHoistedNewtype(named.Obj()) {
		return localScalarTypeHelperRustType(named), true
	}
	if anonymous, local := functionLocalStructRustType(named); local {
		// A struct type declared in a function is the anonymous struct of
		// its fields, which the top-level helpers can name; any other
		// function-local type they cannot (#413).
		return anonymous, anonymous != ""
	}
	rustType := goTypesTypeToRust(named)
	if qualified, ok := currentPackageHelperRustTypePath(named, rustType); ok {
		return qualified, true
	}
	return rustType, true
}

// anonymousStructRustType names the generated struct of an anonymous struct
// type, struct{ A, B int }, when it has one.
func anonymousStructRustType(st *types.Struct) (string, bool) {
	if typeMentionsTypeParam(st) {
		return "", false
	}
	rustType := goTypesTypeToRust(st)
	if !strings.HasPrefix(rustType, "AnonymousStruct") {
		return "", false
	}
	return rustType, true
}

// Rust's array Clone copies these elements by value, including when the
// arrays are nested. Struct and interface elements need their own copy paths.
func anyArrayHasCloneableScalars(array *types.Array) bool {
	elem := types.Unalias(array.Elem())
	for nested, ok := elem.(*types.Array); ok; nested, ok = elem.(*types.Array) {
		elem = types.Unalias(nested.Elem())
	}
	basic, ok := elem.(*types.Basic)
	return ok && basic.Info()&(types.IsBoolean|types.IsInteger|types.IsFloat|types.IsString) != 0
}

func currentPackageHelperRustTypePath(named *types.Named, rustType string) (string, bool) {
	if named == nil || named.Obj() == nil || named.Obj().Pkg() == nil {
		return "", false
	}
	ctx := GetTranspileContext()
	if ctx == nil || ctx.Package == nil || !ctx.UsePackageHelpers {
		return "", false
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.pkg == nil || named.Obj().Pkg() != typeInfo.pkg {
		return "", false
	}
	if named.Obj().Parent() != named.Obj().Pkg().Scope() {
		// A type declared in a function is not the package-level one of
		// its name, which another file may declare.
		return "", false
	}
	typeName := named.Obj().Name()
	moduleName := ctx.Package.TypeModuleNames[typeName]
	if moduleName == "" {
		return "", false
	}
	rustTypeName := RustTypeNameForUse(typeName)
	if rustType != rustTypeName && !strings.HasPrefix(rustType, rustTypeName+"<") {
		return "", false
	}
	return "crate::" + moduleName + "::" + rustType, true
}

// NeedGoChannelIdentity marks that we need GoChannel::go_identity, the
// address an unsafe.Pointer to a channel holds.
func NeedGoChannelIdentity() {
	NeedGoChannel()
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsGoChannelIdentity = true
	}
	markSharedStdlibHelper(func(helpers *HelperTracker) {
		helpers.needsGoChannelIdentity = true
	})
}

// NeedGoTimeRuntime marks that we need the clock and timers that time's
// runtime hooks call.
func NeedGoTimeRuntime() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsGoTimeRuntime = true
	}
}

// NeedGoFips140Indicator marks that we need the FIPS 140-3 service
// indicator crypto/internal/fips140's getIndicator and setIndicator keep.
func NeedGoFips140Indicator() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsGoFips140Indicator = true
	}
}

// NeedGoByteSequence marks that we need the GoByteSequence helper trait.
func NeedGoByteSequence() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsGoByteSequence = true
	}
}

// NeedGoInteger marks that we need the GoInteger helper trait.
func NeedGoInteger() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsGoInteger = true
	}
}

// NeedFormatAnyMap marks that we need the format_any_map helper, and the
// go_display_value its keys print through.
func NeedFormatAnyMap() {
	NeedFormatAny()
	NeedFormatMap()
	// format_any_map copies each value out of its entry before printing it.
	NeedAnyClone()
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsFormatAnyMap = true
	}
}

// NeedFormatAnySlice marks that we need the format_any_slice helper
func NeedFormatAnySlice() {
	NeedFormatAny()
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsFormatAnySlice = true
	}
}

func NeedGoPtrKey() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsGoPtrKey = true
	}
}

func NeedGoAnyPtrKey() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsGoAnyPtrKey = true
	}
	markSharedStdlibHelper(func(helpers *HelperTracker) {
		helpers.needsGoAnyPtrKey = true
	})
}

// NeedGoChannel marks that we need the GoChannel helper struct
func NeedGoSelectSend() {
	NeedGoChannel()
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsGoSelectSend = true
	}
	markSharedStdlibHelper(func(helpers *HelperTracker) {
		helpers.needsGoSelectSend = true
	})
}

func NeedGoChannel() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsGoChannel = true
	}
	markSharedStdlibHelper(func(helpers *HelperTracker) {
		helpers.needsGoChannel = true
	})
}

// NeedWaitGroup marks that we need the WaitGroup helper struct
func NeedWaitGroup() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsWaitGroup = true
	}
}

// NeedGoMutex marks that we need the GoMutex helper struct
func NeedGoMutex() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsGoMutex = true
	}
}

func NeedGoRWMutex() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsGoRWMutex = true
	}
	markSharedStdlibHelper(func(helpers *HelperTracker) {
		helpers.needsGoRWMutex = true
	})
}

// NeedGoOnce marks that we need the GoOnce helper struct
func NeedGoOnce() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsGoOnce = true
	}
}

// NeedGoAtomicUpdate marks that a sync/atomic read-modify-write in a program
// with goroutines calls atomic_update on its target.
func NeedGoAtomicUpdate() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsGoAtomicUpdate = true
	}
}

func NeedGoAtomicPointer() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsGoAtomicPointer = true
		helpers.needsSliceElemPtr = true
	}
}

// NeedGoTypeName marks that we need the go_type_name helper function
// NeedGoErrorValueEq marks that we need go_error_value_eq, which compares
// two errors of a comparable error type by value.
func NeedGoErrorValueEq() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsGoErrorValueEq = true
		TrackImport("Error")
	}
}

// NeedGoErrorChain marks that we need the errors written by fmt.Errorf with
// %w and errors.Join, and the walk over them that errors.Is, errors.As and
// errors.Unwrap make.
func NeedGoErrorChain() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsGoErrorChain = true
		TrackImport("Error")
		trackWrapperImports()
	}
	// With a shared stub crate, GoWrapError is defined there, once for
	// every crate of the program.
	markSharedStdlibHelper(func(helpers *HelperTracker) {
		helpers.needsGoWrapErrorType = true
	})
}

// NeedGoRuntimePrintFloat marks that a float is printed as the builtin
// print and println print it.
func NeedGoRuntimePrintFloat() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsGoRuntimePrintFloat = true
	}
}

// NeedGoFloatString marks that a float is printed as fmt's %v prints it.
func NeedGoFloatString() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsGoFloatString = true
	}
}

// NeedGoDisplayValue records that the code being written calls
// go_display_value, so a module other than the crate root imports it.
// NoteMapValueType marks that go_display_value prints a []float64 or
// []float32 held as a map value with Go's float formatting, when value is
// one (#339).
func NoteMapValueType(value types.Type) {
	if value == nil {
		return
	}
	slice, ok := types.Unalias(value).(*types.Slice)
	if !ok {
		return
	}
	basic, ok := types.Unalias(slice.Elem()).(*types.Basic)
	if !ok || basic.Info()&types.IsFloat == 0 {
		return
	}
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsGoFloatSliceDisplay = true
	}
}

func NeedGoDisplayValue() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsGoDisplayValue = true
	}
}

func NeedGoTypeName() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsGoTypeName = true
		TrackImport("Any")
	}
	if programAnyRuntimeOpsEnabled() {
		NeedGoAnyRuntimeOps()
	}
}

// NeedGoSprintf marks that we need go_sprintf, which formats with a format
// that is only known at run time. It prints through format_any and names
// types through the %T helper.
func NeedGoSprintf() {
	NeedFormatAny()
	NeedGoTypeName()
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsGoSprintf = true
	}
}

// NeedGoFmtScan marks that we need go_fmt_scan, the scanner of fmt.Scan,
// Sscan, Fscan and their ln and f forms.
func NeedGoFmtScan() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsGoFmtScan = true
	}
}

// NeedGoSprintfSpread marks that we need go_sprintf_spread as well, for a
// call that passes its arguments on as a slice.
func NeedGoSprintfSpread() {
	NeedGoSprintf()
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsGoSprintfSpread = true
	}
}

// NeedGoSprintfArgIndex marks that go_sprintf must read explicit argument
// indexes, %[2]d, which a format the program writes has.
func NeedGoSprintfArgIndex() {
	NeedGoSprintf()
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsGoSprintfArgIndex = true
	}
}

// NoteFormatArgIndexLiteral marks that go_sprintf, when the program has it,
// must read explicit argument indexes. A string literal with %[2]d in it is
// most likely a format, and it reaches go_sprintf through a parameter, as in
// a logf(format string, args ...any) wrapper, where the call cannot see it.
func NoteFormatArgIndexLiteral() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsGoSprintfArgIndex = true
	}
}

// NeedBase64 marks that we need the base64 helper functions
func NeedBase64() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsBase64 = true
	}
}

// NeedHexFormat marks that we need byte-slice hexadecimal formatting
func NeedHexFormat() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsHexFormat = true
	}
}

// NeedStrconvFormat marks that we need strconv formatting helpers
func NeedStrconvFormat() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsStrconvFormat = true
	}
}

// NeedJsonEscape marks that we need JSON string escaping helpers
func NeedJsonEscape() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsJsonEscape = true
	}
}

// NeedGoSliceAppendInterfaces marks that the program appends to a []any,
// whose growth copies the elements with go_any_clone (#581).
func NeedGoSliceAppendInterfaces() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsGoSliceAppendInterfaces = true
	}
}

// NeedGoSliceAppendCopying marks that the program appends to a slice of
// structs, whose growth copies the elements with go_slice_append_copying.
func NeedGoSliceAppendCopying() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsGoSliceAppendCopying = true
	}
}

// NeedGoFuncValue marks that the program copies func values with
// GoFuncValue::go_func_value.
func NeedGoFuncValue() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsGoFuncValue = true
	}
}

// NeedGoNilAny marks that the program stores a nil interface value in a
// slot that holds a bare Box<dyn Any>, such as a []any element or a
// ...any argument: the box holds GoNilAny, which copies, prints and
// compares as nil.
func NeedGoNilAny() {
	helpers := activeHelperTracker()
	if helpers == nil {
		return
	}
	helpers.needsGoNilAny = true
	if helpers.anyCloneTypes == nil {
		helpers.anyCloneTypes = make(map[string]bool)
	}
	helpers.anyCloneTypes[goNilAnyType] = true
	if helpers.anyFormatArms == nil {
		helpers.anyFormatArms = make(map[string]anyFormatArm)
	}
	helpers.anyFormatArms[goNilAnyType] = anyFormatArm{expr: `"<nil>".to_string()`}
	if helpers.anyTypeNames == nil {
		helpers.anyTypeNames = make(map[string]string)
	}
	helpers.anyTypeNames[goNilAnyType] = "<nil>"
}

// NeedOsArgs marks that we need the os.Args helper.
func NeedOsArgs() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsOsArgs = true
	}
}

// NeedSliceElemPtr marks that we need slice element pointer helpers.
func NeedSliceElemPtr() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsSliceElemPtr = true
	}
}

// NeedGoTime marks that we need time.Time helpers
func NeedGoTime() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsGoTime = true
	}
	markSharedStdlibHelper(func(helpers *HelperTracker) {
		helpers.needsGoTime = true
	})
}

// NeedGoTimer marks that we need time.Timer helpers
func NeedGoTimer() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsGoTimer = true
		helpers.needsGoChannel = true
		helpers.needsGoTime = true
	}
	markSharedStdlibHelper(func(helpers *HelperTracker) {
		helpers.needsGoTime = true
	})
}

// NeedGoAfter marks that we need time.After helpers
func NeedGoAfter() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsGoAfter = true
		helpers.needsGoChannel = true
		helpers.needsGoTime = true
	}
	markSharedStdlibHelper(func(helpers *HelperTracker) {
		helpers.needsGoTime = true
	})
}

// NeedGoTicker marks that we need time.Ticker helpers
func NeedGoTicker() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsGoTicker = true
		helpers.needsGoChannel = true
		helpers.needsGoTime = true
	}
	markSharedStdlibHelper(func(helpers *HelperTracker) {
		helpers.needsGoTime = true
	})
}

// NeedGoTick marks that we need time.Tick helpers
func NeedGoTick() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsGoTick = true
		helpers.needsGoChannel = true
		helpers.needsGoTime = true
	}
	markSharedStdlibHelper(func(helpers *HelperTracker) {
		helpers.needsGoTime = true
	})
}

// NeedGoContext marks that we need context.Context helpers
func NeedGoContext() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsGoContext = true
		helpers.needsGoChannel = true
	}
	markSharedStdlibHelper(func(helpers *HelperTracker) {
		helpers.needsGoContext = true
		helpers.needsGoChannel = true
	})
}

// NeedGoRand marks that we need math/rand helpers
func NeedGoRand() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsGoRand = true
	}
}

// NeedReflect marks that we need reflection metadata helpers
func NeedReflect() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsReflect = true
	}
	RegisterExternalIntegerTypeStub("reflect_Kind", "u64")
}

// NeedGoHttpResponse marks that we need minimal HTTP response/body helpers.
func NeedGoHttpResponse() {
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsGoHttpResponse = true
	}
}
