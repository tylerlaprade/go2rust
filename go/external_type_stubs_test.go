package main

import (
	"fmt"
	goast "go/ast"
	goconstant "go/constant"
	goparser "go/parser"
	gotoken "go/token"
	gotypes "go/types"
	"os"
	"path/filepath"
	"strings"
	"testing"
)

func TestSourcePackageTypesDoNotRegisterExternalStubs(t *testing.T) {
	prevContext := currentContext
	ctx := &TranspileContext{
		Package: NewPackageState(),
		File:    NewFileState(NewImportTracker(), &HelperTracker{}, nil),
	}
	SetTranspileContext(ctx)
	defer SetTranspileContext(prevContext)

	RegisterExternalTypeStub("go_ast::ArrayType")
	RegisterExternalTypeStubInterface("go_ast::Expr")
	RegisterExternalIntegerTypeStub("go_token::Token", "i32")
	RegisterExternalTypeStubFieldByRustType("go_ast::ArrayType", "elt", "go_ast::Expr")

	if len(ctx.File.ExternalTypeStubs) != 0 {
		t.Fatalf("source-package Rust paths must not be emitted as external stubs: %#v", ctx.File.ExternalTypeStubs)
	}
	if len(ctx.File.ExternalTypeStubInterfaces) != 0 {
		t.Fatalf("source-package Rust paths must not be emitted as external interfaces: %#v", ctx.File.ExternalTypeStubInterfaces)
	}
	if len(ctx.File.ExternalTypeStubIntegerTypes) != 0 {
		t.Fatalf("source-package Rust paths must not be emitted as external integer types: %#v", ctx.File.ExternalTypeStubIntegerTypes)
	}
	if len(ctx.File.ExternalTypeStubFields) != 0 {
		t.Fatalf("source-package Rust paths must not get stub fields: %#v", ctx.File.ExternalTypeStubFields)
	}
}

func TestTokenPackageConstantsRegisterTokenIntegerStub(t *testing.T) {
	prevContext := currentContext
	ctx := &TranspileContext{
		Package: NewPackageState(),
		File:    NewFileState(NewImportTracker(), &HelperTracker{}, nil),
	}
	SetTranspileContext(ctx)
	defer SetTranspileContext(prevContext)

	tokenPkg := gotypes.NewPackage("go/token", "token")
	tokenName := gotypes.NewTypeName(gotoken.NoPos, tokenPkg, "Token", nil)
	tokenType := gotypes.NewNamed(tokenName, gotypes.Typ[gotypes.Int], nil)
	RegisterExternalPackageStubConstantValue("token", rustConstName("ADD"), tokenType, goconstant.MakeInt64(12))

	if got := ctx.File.ExternalTypeStubIntegerTypes["token_Token"]; got != "i64" {
		t.Fatalf("token package constants should register token_Token as i64, got %q", got)
	}

	got := generateExternalStubs(
		ctx.File.ExternalTypeStubs,
		ctx.File.ExternalTypeStubInterfaces,
		ctx.File.ExternalTypeStubIntegerTypes,
		ctx.File.ExternalTypeStubTupleTypes,
		ctx.File.ExternalTypeStubFields,
		ctx.File.ExternalTypeStubMethods,
		ctx.File.ExternalTypeStubConversions,
		ctx.File.ExternalPackageStubs,
	)
	for _, want := range []string{
		"pub struct token_Token(pub i64);",
		"pub const A_D_D: token_Token = token_Token(12);",
	} {
		if !strings.Contains(got, want) {
			t.Fatalf("token package constants should use token_Token integer stub %q:\n%s", want, got)
		}
	}
	if strings.Contains(got, "pub const S_U_B: token_Token") {
		t.Fatalf("token package constants should not synthesize unreferenced token values:\n%s", got)
	}
}

func TestAstPackageConstantsUseGenericConstStub(t *testing.T) {
	prevContext := currentContext
	ctx := &TranspileContext{
		Package: NewPackageState(),
		File:    NewFileState(NewImportTracker(), &HelperTracker{}, nil),
	}
	SetTranspileContext(ctx)
	defer SetTranspileContext(prevContext)

	astPkg := gotypes.NewPackage("go/ast", "ast")
	chanDirName := gotypes.NewTypeName(gotoken.NoPos, astPkg, "ChanDir", nil)
	chanDirType := gotypes.NewNamed(chanDirName, gotypes.Typ[gotypes.Int], nil)
	RegisterExternalPackageStubConstantValue("ast", rustConstName("SEND"), chanDirType, goconstant.MakeInt64(1))
	RegisterExternalPackageStubConstantValue("ast", rustConstName("RECV"), chanDirType, goconstant.MakeInt64(2))

	if got := ctx.File.ExternalTypeStubIntegerTypes["ast_ChanDir"]; got != "i64" {
		t.Fatalf("ast package constants should register ast_ChanDir as i64, got %q", got)
	}

	got := generateExternalStubs(
		ctx.File.ExternalTypeStubs,
		ctx.File.ExternalTypeStubInterfaces,
		ctx.File.ExternalTypeStubIntegerTypes,
		ctx.File.ExternalTypeStubTupleTypes,
		ctx.File.ExternalTypeStubFields,
		ctx.File.ExternalTypeStubMethods,
		ctx.File.ExternalTypeStubConversions,
		ctx.File.ExternalPackageStubs,
	)
	for _, want := range []string{
		"pub struct ast_ChanDir(pub i64);",
		"pub const R_E_C_V: ast_ChanDir = ast_ChanDir(2);",
		"pub const S_E_N_D: ast_ChanDir = ast_ChanDir(1);",
	} {
		if !strings.Contains(got, want) {
			t.Fatalf("ast package constants should use generic typed const stub %q:\n%s", want, got)
		}
	}
	for _, unwanted := range []string{
		"pub trait GoStringArg",
		"ast_ChanDir(0)",
	} {
		if strings.Contains(got, unwanted) {
			t.Fatalf("ast package constants should not use AST package writer surface %q:\n%s", unwanted, got)
		}
	}
}

func TestSourceMappedStdlibPackageIsNotStubBacked(t *testing.T) {
	prevContext := currentContext
	ctx := &TranspileContext{
		Package:        NewPackageState(),
		File:           NewFileState(NewImportTracker(), &HelperTracker{}, nil),
		PackageMapping: map[string]string{"go/types": "go_types"},
	}
	SetTranspileContext(ctx)
	defer SetTranspileContext(prevContext)

	if !isSourceMappedPackagePath("go/types") {
		t.Fatalf("go/types should be source-mapped")
	}
	if isStubBackedStdlibPackagePath("go/types") {
		t.Fatalf("source-mapped go/types must not be stub-backed")
	}
	if !isStubBackedStdlibPackagePath("go/ast") {
		t.Fatalf("unmapped go/ast should still be stub-backed")
	}
}

func TestGenericExternalPackageStubFunctionUsesSignatureTypeParams(t *testing.T) {
	prevContext := currentContext
	ctx := &TranspileContext{
		Package: NewPackageState(),
		File:    NewFileState(NewImportTracker(), &HelperTracker{}, nil),
	}
	SetTranspileContext(ctx)
	defer SetTranspileContext(prevContext)

	pkg := gotypes.NewPackage("slices", "slices")
	anyConstraint := gotypes.NewInterfaceType(nil, nil).Complete()
	elemName := gotypes.NewTypeName(gotoken.NoPos, pkg, "E", nil)
	elemParam := gotypes.NewTypeParam(elemName, anyConstraint)
	sliceConstraint := gotypes.NewInterfaceType(nil, []gotypes.Type{
		gotypes.NewUnion([]*gotypes.Term{
			gotypes.NewTerm(true, gotypes.NewSlice(elemParam)),
		}),
	}).Complete()
	sliceName := gotypes.NewTypeName(gotoken.NoPos, pkg, "S", nil)
	sliceParam := gotypes.NewTypeParam(sliceName, sliceConstraint)
	sig := gotypes.NewSignatureType(
		nil,
		nil,
		[]*gotypes.TypeParam{sliceParam, elemParam},
		gotypes.NewTuple(gotypes.NewVar(gotoken.NoPos, pkg, "s", sliceParam)),
		gotypes.NewTuple(gotypes.NewVar(gotoken.NoPos, pkg, "", sliceParam)),
		false,
	)

	RegisterExternalPackageStubFunction("slices", pkg, "clip", sig)
	got := GenerateExternalTypeStubs()
	for _, want := range []string{
		"pub fn clip<S, E>(",
		"_arg0: Rc<RefCell<Option<Vec<Rc<RefCell<Option<E>>>>>",
		"-> Rc<RefCell<Option<Vec<Rc<RefCell<Option<E>>>>>",
	} {
		if !strings.Contains(got, want) {
			t.Fatalf("generic external stub should preserve typed signature piece %q:\n%s", want, got)
		}
	}
	if strings.Contains(got, "pub fn clip<T0>") || strings.Contains(got, "pub fn clip<S, E, T0>") {
		t.Fatalf("generic external stub should not invent value-parameter generics:\n%s", got)
	}
}

func TestExternalPackageStubConstantsPreserveGoTypesValues(t *testing.T) {
	got := generateExternalStubs(
		nil,
		nil,
		nil,
		nil,
		nil,
		nil,
		nil,
		map[string]*externalPackageStub{
			"goarch": {
				Constants: map[string]string{
					"PTR_SIZE": "i32",
				},
				ConstantValues: map[string]goconstant.Value{
					"PTR_SIZE": goconstant.MakeInt64(8),
				},
			},
		},
	)

	if !strings.Contains(got, "pub const PTR_SIZE: i32 = 8;") {
		t.Fatalf("external package stub constants should preserve go/types values:\n%s", got)
	}
	if strings.Contains(got, "pub const PTR_SIZE: i32 = 0;") {
		t.Fatalf("external package stub constants must not silently default typed values:\n%s", got)
	}
}

func TestExternalPackageStubStringConstantsUseStaticStr(t *testing.T) {
	got := generateExternalStubs(
		nil,
		nil,
		nil,
		nil,
		nil,
		nil,
		nil,
		map[string]*externalPackageStub{
			"goos": {
				Constants: map[string]string{
					"G_O_O_S": "&'static str",
				},
				ConstantValues: map[string]goconstant.Value{
					"G_O_O_S": goconstant.MakeString("darwin"),
				},
			},
		},
	)

	if !strings.Contains(got, `pub const G_O_O_S: &'static str = "darwin";`) {
		t.Fatalf("external string constants should use a Rust const-compatible string type:\n%s", got)
	}
	if strings.Contains(got, `pub const G_O_O_S: String = "darwin";`) {
		t.Fatalf("external string constants must not emit non-const String values:\n%s", got)
	}
}

func TestRegisterExternalPackageSelectorPreservesConstValue(t *testing.T) {
	prevContext := currentContext
	prevTypeInfo := GetTypeInfo()
	prevImports := goPackageImports
	ctx := &TranspileContext{
		Package: NewPackageState(),
		File:    NewFileState(NewImportTracker(), &HelperTracker{}, nil),
	}
	SetTranspileContext(ctx)
	goPackageImports = map[string]string{"goarch": "internal/goarch"}
	defer func() {
		SetTranspileContext(prevContext)
		SetTypeInfo(prevTypeInfo)
		goPackageImports = prevImports
	}()

	pkg := gotypes.NewPackage("internal/goarch", "goarch")
	selIdent := goast.NewIdent("PtrSize")
	SetTypeInfo(&TypeInfo{
		info: &gotypes.Info{
			Uses: map[*goast.Ident]gotypes.Object{
				selIdent: gotypes.NewConst(gotoken.NoPos, pkg, "PtrSize", gotypes.Typ[gotypes.Int], goconstant.MakeInt64(8)),
			},
		},
	})

	RegisterExternalPackageSelector(&goast.SelectorExpr{X: goast.NewIdent("goarch"), Sel: selIdent})

	stub := ctx.File.ExternalPackageStubs["goarch"]
	if stub == nil {
		t.Fatalf("goarch selector should register an external package stub")
	}
	if got := stub.ConstantValues["PTR_SIZE"]; got == nil || got.String() != "8" {
		t.Fatalf("goarch PtrSize value was not preserved, got %#v", got)
	}
}

func TestRegisterExternalPackageSelectorPreservesStringConstType(t *testing.T) {
	prevContext := currentContext
	prevTypeInfo := GetTypeInfo()
	prevImports := goPackageImports
	ctx := &TranspileContext{
		Package: NewPackageState(),
		File:    NewFileState(NewImportTracker(), &HelperTracker{}, nil),
	}
	SetTranspileContext(ctx)
	goPackageImports = map[string]string{"goos": "internal/goos"}
	defer func() {
		SetTranspileContext(prevContext)
		SetTypeInfo(prevTypeInfo)
		goPackageImports = prevImports
	}()

	pkg := gotypes.NewPackage("internal/goos", "goos")
	selIdent := goast.NewIdent("GOOS")
	SetTypeInfo(&TypeInfo{
		info: &gotypes.Info{
			Uses: map[*goast.Ident]gotypes.Object{
				selIdent: gotypes.NewConst(gotoken.NoPos, pkg, "GOOS", gotypes.Typ[gotypes.String], goconstant.MakeString("darwin")),
			},
		},
	})

	RegisterExternalPackageSelector(&goast.SelectorExpr{X: goast.NewIdent("goos"), Sel: selIdent})

	stub := ctx.File.ExternalPackageStubs["goos"]
	if stub == nil {
		t.Fatalf("goos selector should register an external package stub")
	}
	if got := stub.Constants["G_O_O_S"]; got != "&'static str" {
		t.Fatalf("goos GOOS should register as a Rust const-compatible string, got %q", got)
	}
	if got := stub.ConstantValues["G_O_O_S"]; got == nil || goconstant.StringVal(got) != "darwin" {
		t.Fatalf("goos GOOS value was not preserved, got %#v", got)
	}
}

func TestPackageExternalStubsUseCanonicalMutexWrapperName(t *testing.T) {
	prevContext := currentContext
	prevCD := GetConcurrencyDetector()
	imports := NewImportTracker()
	imports.ReserveName("Mutex")
	ctx := &TranspileContext{
		Package:                 NewPackageState(),
		File:                    NewFileState(imports, &HelperTracker{}, nil),
		Imports:                 imports,
		UsePackageExternalStubs: true,
	}
	cd := NewConcurrencyDetector()
	cd.hasGoroutines = true
	SetConcurrencyDetector(cd)
	SetTranspileContext(ctx)
	defer func() {
		SetTranspileContext(prevContext)
		SetConcurrencyDetector(prevCD)
	}()

	got := wrappedExternalStubType("usize")
	if got != "Arc<GoCell<Option<usize>>>" {
		t.Fatalf("package external stubs should store canonical Mutex wrapper, got %q", got)
	}
	RegisterExternalTypeStubFieldByRustType("abi_Type", "equal", "Arc<StdMutex<Option<usize>>>")
	fieldType := ctx.Package.ExternalTypeStubFields["abi_Type"]["equal"]
	if fieldType != "Arc<GoCell<Option<usize>>>" {
		t.Fatalf("package external stub fields should canonicalize Mutex wrapper, got %q", fieldType)
	}
}

func TestExternalPackageTimeAfterFuncStubEmitsGoTimerHelper(t *testing.T) {
	got := generateExternalStubs(
		nil,
		nil,
		nil,
		nil,
		nil,
		nil,
		nil,
		map[string]*externalPackageStub{
			"time": {
				Functions: map[string]externalPackageStubFunction{
					"after_func": {
						ParamCount:  2,
						ReturnTypes: []string{"GoTimer"},
					},
				},
			},
		},
	)

	if !strings.Contains(got, "struct GoTimer") {
		t.Fatalf("time.AfterFunc stub returning GoTimer should emit the helper type:\n%s", got)
	}
	if !strings.Contains(got, "pub fn after_func") {
		t.Fatalf("time.AfterFunc package stub was not emitted:\n%s", got)
	}
}

func TestFilepathPureFunctionsStayOffExternalBridge(t *testing.T) {
	got := generateExternalStubs(
		nil,
		nil,
		nil,
		nil,
		nil,
		nil,
		nil,
		map[string]*externalPackageStub{
			"filepath": {
				Functions: map[string]externalPackageStubFunction{
					"abs": {
						ParamCount:  1,
						ReturnTypes: []string{wrappedExternalStubType("String"), wrappedExternalStubType("Box<dyn std::error::Error>")},
					},
					"base": {
						ParamCount:  1,
						ReturnTypes: []string{wrappedExternalStubType("String")},
					},
					"clean": {
						ParamCount:  1,
						ReturnTypes: []string{wrappedExternalStubType("String")},
					},
					"dir": {
						ParamCount:  1,
						ReturnTypes: []string{wrappedExternalStubType("String")},
					},
					"is_abs": {
						ParamCount:  1,
						ReturnTypes: []string{"bool"},
					},
					"join": {
						ParamCount:  1,
						ReturnTypes: []string{wrappedExternalStubType("String")},
					},
				},
			},
		},
	)

	if !strings.Contains(got, "pub fn abs") {
		t.Fatalf("OS-tied filepath.Abs bridge should remain available:\n%s", got)
	}
	for _, unwanted := range []string{
		"pub fn base",
		"pub fn clean",
		"pub fn dir",
		"pub fn is_abs",
		"pub fn join",
		"pub trait GoPathJoinArgs",
	} {
		if strings.Contains(got, unwanted) {
			t.Fatalf("pure path/filepath function %q should come from source-transpiled path/filepath, not the external bridge:\n%s", unwanted, got)
		}
	}
}

func TestJsonSupportHelpersDecodeUnsignedAndFixedArrays(t *testing.T) {
	var out strings.Builder
	writeJsonSupportHelpers(&out)
	got := out.String()

	for _, want := range []string{
		"impl GoJsonDecode for u16",
		"impl GoJsonDecode for usize",
		"impl<T, const N: usize> GoJsonDecode for [T; N]",
	} {
		if !strings.Contains(got, want) {
			t.Fatalf("JSON support helpers should include %q:\n%s", want, got)
		}
	}
}

func TestJsonValidStubChecksCompleteJsonInput(t *testing.T) {
	pkg := &externalPackageStub{
		Functions: map[string]externalPackageStubFunction{
			"valid": {ParamCount: 1, ReturnTypes: []string{"bool"}},
		},
	}
	if !externalStubsNeedJsonSupport(nil, map[string]*externalPackageStub{"json": pkg}) {
		t.Fatal("json.Valid should request the existing JSON input helpers")
	}

	var out strings.Builder
	writeJsonPackageStub(&out, pkg)
	got := out.String()
	if strings.Contains(got, "generic stub function body has no implementation") {
		t.Fatalf("json.Valid should not use the generic stub panic:\n%s", got)
	}
	for _, want := range []string{
		"pub fn valid<T0: GoJsonInputArg>",
		"let bytes = _arg0.into_go_json_bytes()",
		"let mut depth = 0usize",
		"if depth > 10_000 { return false; }",
		"let text = String::from_utf8_lossy(&bytes)",
		"serde_json::from_str::<Box<serde_json::value::RawValue>>(&text).is_ok()",
	} {
		if !strings.Contains(got, want) {
			t.Fatalf("json.Valid shim should include %q:\n%s", want, got)
		}
	}
}

func TestJsonSupportHelpersFullyQualifyBTreeMap(t *testing.T) {
	var out strings.Builder
	writeJsonSupportHelpers(&out)
	got := out.String()
	for _, want := range []string{
		"impl<V> GoJsonDecode for std::collections::BTreeMap<String, V>",
		"let mut out = std::collections::BTreeMap::new()",
	} {
		if !strings.Contains(got, want) {
			t.Fatalf("JSON support helpers should include %q:\n%s", want, got)
		}
	}
}

func TestPackageExternalStubsDoNotEmitJsonSupportByDefault(t *testing.T) {
	pkg := NewPackageState()
	pkg.ExternalPackageStubs["path"] = &externalPackageStub{
		Constants: map[string]string{
			"SEP": "u8",
		},
	}

	got := GeneratePackageExternalStubs(pkg)
	if !strings.Contains(got, "pub const SEP: u8") {
		t.Fatalf("test setup should emit a non-JSON package stub:\n%s", got)
	}
	for _, unwanted := range []string{
		"pub use serde_json",
		"GoJsonDecode",
		"GoJsonInputArg",
		"GoJsonDecodeTarget",
	} {
		if strings.Contains(got, unwanted) {
			t.Fatalf("non-JSON package stubs should not emit JSON bridge support %q:\n%s", unwanted, got)
		}
	}
}

func TestPackageExternalStubsEmitJsonSupportWhenDecodeNeeded(t *testing.T) {
	pkg := NewPackageState()
	pkg.JsonDecodeSupportNeeded = true

	got := GeneratePackageExternalStubs(pkg)
	for _, want := range []string{
		"pub use serde_json",
		"pub trait GoJsonDecode",
		"pub trait GoJsonDecodeTarget",
	} {
		if !strings.Contains(got, want) {
			t.Fatalf("JSON decode package support should emit %q:\n%s", want, got)
		}
	}
}

func TestSharedStdlibStubCrateOmitsSerdeJsonWhenUnused(t *testing.T) {
	pkg := NewPackageState()
	pkg.ExternalPackageStubs["path"] = &externalPackageStub{
		Constants: map[string]string{
			"SEP": "u8",
		},
	}

	dir := t.TempDir()
	if err := WriteSharedStdlibStubCrate(dir, []*PackageState{pkg}, nil); err != nil {
		t.Fatalf("WriteSharedStdlibStubCrate error = %v", err)
	}
	cargoToml, err := os.ReadFile(filepath.Join(dir, "vendor", sharedStdlibStubCrateName, "Cargo.toml"))
	if err != nil {
		t.Fatalf("ReadFile(Cargo.toml) error = %v", err)
	}
	if strings.Contains(string(cargoToml), "serde_json") {
		t.Fatalf("non-JSON shared stdlib stub crate should not depend on serde_json:\n%s", cargoToml)
	}
	lib, err := os.ReadFile(filepath.Join(dir, "vendor", sharedStdlibStubCrateName, "lib.rs"))
	if err != nil {
		t.Fatalf("ReadFile(lib.rs) error = %v", err)
	}
	if strings.Contains(string(lib), "pub use serde_json") || strings.Contains(string(lib), "GoJsonDecode") {
		t.Fatalf("non-JSON shared stdlib stub crate should not emit JSON helper bridge:\n%s", lib)
	}
}

func TestSharedStdlibStubCrateIncludesSerdeJsonWhenJsonDecodeNeeded(t *testing.T) {
	pkg := NewPackageState()
	pkg.JsonDecodeSupportNeeded = true

	dir := t.TempDir()
	if err := WriteSharedStdlibStubCrate(dir, []*PackageState{pkg}, nil); err != nil {
		t.Fatalf("WriteSharedStdlibStubCrate error = %v", err)
	}
	cargoToml, err := os.ReadFile(filepath.Join(dir, "vendor", sharedStdlibStubCrateName, "Cargo.toml"))
	if err != nil {
		t.Fatalf("ReadFile(Cargo.toml) error = %v", err)
	}
	if !strings.Contains(string(cargoToml), "serde_json = { version = \"1\", features = [\"raw_value\"] }") {
		t.Fatalf("JSON shared stdlib stub crate should depend on serde_json:\n%s", cargoToml)
	}
}

// A stub method that returns a complex number, as reflect.Value.Complex
// does for encoding/binary translated from source, makes the shared stub
// crate depend on num.
func TestSharedStdlibStubCrateIncludesNumForComplexStubs(t *testing.T) {
	pkg := NewPackageState()
	pkg.ExternalTypeStubs["reflect_Value"] = true
	pkg.ExternalTypeStubMethods["reflect_Value"] = map[string]externalTypeStubMethod{
		"complex": {ReturnTypes: []string{"num::Complex<f64>"}},
	}

	dir := t.TempDir()
	if err := WriteSharedStdlibStubCrate(dir, []*PackageState{pkg}, nil); err != nil {
		t.Fatalf("WriteSharedStdlibStubCrate error = %v", err)
	}
	lib, err := os.ReadFile(filepath.Join(dir, "vendor", sharedStdlibStubCrateName, "lib.rs"))
	if err != nil {
		t.Fatalf("ReadFile(lib.rs) error = %v", err)
	}
	if !strings.Contains(string(lib), "num::Complex") {
		t.Fatalf("expected a num::Complex stub in:\n%s", lib)
	}
	cargoToml, err := os.ReadFile(filepath.Join(dir, "vendor", sharedStdlibStubCrateName, "Cargo.toml"))
	if err != nil {
		t.Fatalf("ReadFile(Cargo.toml) error = %v", err)
	}
	if !strings.Contains(string(cargoToml), "num = \"0.4\"") {
		t.Fatalf("a stub crate with num::Complex should depend on num:\n%s", cargoToml)
	}
}

func TestPackageNeedsJsonDecodeSupportUsesGoTypes(t *testing.T) {
	if jsonDecodeSupportForSource(t, `package main

import "encoding/json"

type payload struct {
	Name string
}

func encode(p payload) {
	_, _ = json.Marshal(p)
}
`) {
		t.Fatalf("json.Marshal should not require JSON decode bridge support")
	}

	if !jsonDecodeSupportForSource(t, `package main

import "encoding/json"

type payload struct {
	Name string
}

func decode(data []byte) {
	var p payload
	_ = json.Unmarshal(data, &p)
}
`) {
		t.Fatalf("json.Unmarshal should require JSON decode bridge support")
	}

	if !jsonDecodeSupportForSource(t, `package main

import . "encoding/json"

type payload struct {
	Name string
}

func decode(data []byte) {
	var p payload
	_ = Unmarshal(data, &p)
}
`) {
		t.Fatalf("dot-imported encoding/json.Unmarshal should require JSON decode bridge support")
	}
}

func jsonDecodeSupportForSource(t *testing.T, source string) bool {
	t.Helper()
	fileSet := gotoken.NewFileSet()
	file, err := goparser.ParseFile(fileSet, "main.go", source, goparser.ParseComments|goparser.SkipObjectResolution)
	if err != nil {
		t.Fatalf("ParseFile error = %v", err)
	}
	typeInfo, err := NewTypeInfo([]*goast.File{file}, fileSet)
	if err != nil {
		t.Fatalf("NewTypeInfo error = %v", err)
	}
	return packageNeedsJsonDecodeSupport([]*goast.File{file}, typeInfo)
}

func TestJsonDecoderMoreMatchesBareBoolSignature(t *testing.T) {
	var out strings.Builder
	writeJsonDecoderStub(&out)
	got := out.String()

	if strings.Contains(got, "pub fn more(&self) -> Arc<") ||
		strings.Contains(got, "Some::<bool>(has_more)") {
		t.Fatalf("json.Decoder.More shim should return a bare bool for the generated scalar ABI:\n%s", got)
	}
	if !strings.Contains(got, "pub fn more(&self) -> bool") ||
		!strings.Contains(got, "        has_more\n") {
		t.Fatalf("json.Decoder.More shim should expose the computed bool directly:\n%s", got)
	}
}

// The decoder's error field is a GoCell, so the constructor that reads
// the input makes a GoCell too: a Mutex there kept every program that made
// a json.Decoder from building.
func TestJsonDecoderInputErrorIsACell(t *testing.T) {
	var out strings.Builder
	writeJsonDecoderStub(&out)
	got := out.String()
	if !strings.Contains(got, "error: std::sync::Arc<GoCell<Option<String>>>,") {
		t.Fatalf("json.Decoder shim should hold its error in a GoCell:\n%s", got)
	}
	if strings.Contains(got, "std::sync::Mutex::new(error)") || !strings.Contains(got, "error: std::sync::Arc::new(GoCell::new(error)),") {
		t.Fatalf("json.Decoder shim should make its error's GoCell from the input:\n%s", got)
	}
}

func TestSourceMappedStdlibCompositeLiteralDoesNotRegisterStubFields(t *testing.T) {
	prevContext := currentContext
	ctx := &TranspileContext{
		Package:        NewPackageState(),
		File:           NewFileState(NewImportTracker(), &HelperTracker{}, nil),
		PackageMapping: map[string]string{"go/types": "go_types"},
	}
	SetTranspileContext(ctx)
	defer SetTranspileContext(prevContext)

	named, structType := testExternalTypesBasicStruct()
	registerExternalStructCompositeLiteralFields(named, structType, []goast.Expr{
		&goast.KeyValueExpr{Key: goast.NewIdent("name"), Value: &goast.BasicLit{Kind: gotoken.STRING, Value: `"x"`}},
	})

	if len(ctx.File.ExternalTypeStubs) != 0 {
		t.Fatalf("source-mapped stdlib type should not register a stub: %#v", ctx.File.ExternalTypeStubs)
	}
	if len(ctx.File.ExternalTypeStubFields) != 0 {
		t.Fatalf("source-mapped stdlib type should not register stub fields: %#v", ctx.File.ExternalTypeStubFields)
	}
}

func TestUnmappedStdlibCompositeLiteralStillRegistersStubFields(t *testing.T) {
	prevContext := currentContext
	ctx := &TranspileContext{
		Package: NewPackageState(),
		File:    NewFileState(NewImportTracker(), &HelperTracker{}, nil),
	}
	SetTranspileContext(ctx)
	defer SetTranspileContext(prevContext)

	named, structType := testExternalTypesBasicStruct()
	registerExternalStructCompositeLiteralFields(named, structType, []goast.Expr{
		&goast.KeyValueExpr{Key: goast.NewIdent("name"), Value: &goast.BasicLit{Kind: gotoken.STRING, Value: `"x"`}},
	})

	if !ctx.File.ExternalTypeStubs["types_Basic"] {
		t.Fatalf("unmapped stdlib type should still register a stub: %#v", ctx.File.ExternalTypeStubs)
	}
	fields := ctx.File.ExternalTypeStubFields["types_Basic"]
	if fields == nil || fields["name"] == "" {
		t.Fatalf("unmapped stdlib type should register requested field: %#v", ctx.File.ExternalTypeStubFields)
	}
}

func testExternalTypesBasicStruct() (*gotypes.Named, *gotypes.Struct) {
	pkg := gotypes.NewPackage("go/types", "types")
	field := gotypes.NewField(gotoken.NoPos, pkg, "name", gotypes.Typ[gotypes.String], false)
	structType := gotypes.NewStruct([]*gotypes.Var{field}, nil)
	named := gotypes.NewNamed(gotypes.NewTypeName(gotoken.NoPos, pkg, "Basic", nil), structType, nil)
	return named, structType
}

func TestRegisterTypesBasicDoesNotRegisterRetiredFieldTypes(t *testing.T) {
	prevContext := currentContext
	ctx := &TranspileContext{
		Package: NewPackageState(),
		File:    NewFileState(NewImportTracker(), &HelperTracker{}, nil),
	}
	SetTranspileContext(ctx)
	defer SetTranspileContext(prevContext)

	RegisterExternalTypeStub("types_Basic")
	if ctx.File.ExternalTypeStubs["types_BasicKind"] {
		t.Fatalf("registering types_Basic must not pull in retired types_BasicKind fields: %#v", ctx.File.ExternalTypeStubs)
	}
	if ctx.File.ExternalTypeStubs["types_BasicInfo"] {
		t.Fatalf("registering types_Basic must not pull in retired types_BasicInfo fields: %#v", ctx.File.ExternalTypeStubs)
	}
	if ctx.File.ExternalTypeStubIntegerTypes["types_BasicKind"] != "" {
		t.Fatalf("types_BasicKind integer stub should be registered only by real uses: %#v", ctx.File.ExternalTypeStubIntegerTypes)
	}
	if ctx.File.ExternalTypeStubIntegerTypes["types_BasicInfo"] != "" {
		t.Fatalf("types_BasicInfo integer stub should be registered only by real uses: %#v", ctx.File.ExternalTypeStubIntegerTypes)
	}
}

// Registering types_Config.Check must not pull in the retired subprocess
// bridge. Source-transpiled go/types owns Config.Check behavior now.
func TestTypesConfigCheckStubIsRetired(t *testing.T) {
	noCheck := generateExternalStubs(
		map[string]bool{"types_Config": true},
		nil, nil, nil, nil,
		map[string]map[string]externalTypeStubMethod{},
		nil, nil,
	)
	if strings.Contains(noCheck, "GoTypesBridgeStringArg") {
		t.Fatalf("bridge support must not appear without types.Config.Check usage:\n%s", noCheck)
	}

	withCheck := generateExternalStubs(
		map[string]bool{"types_Config": true},
		nil, nil, nil, nil,
		map[string]map[string]externalTypeStubMethod{
			"types_Config": {"check": externalTypeStubMethod{}},
		},
		nil, nil,
	)
	for _, unwanted := range []string{
		"GoTypesBridgeStringArg",
		"__go_types_config_check",
		"pub fn check",
	} {
		if strings.Contains(withCheck, unwanted) {
			t.Fatalf("types.Config.Check external stub must be retired; found %q:\n%s", unwanted, withCheck)
		}
	}
}

func TestAtomicUint64StubSupportsStoreAndCompareAndSwap(t *testing.T) {
	got := generateExternalStubs(
		map[string]bool{"atomic_Uint64": true},
		nil, nil, nil, nil, nil, nil, nil,
	)

	for _, want := range []string{
		"pub fn store<T0: 'static>(&self, arg0: T0)",
		"pub fn compare_and_swap<T0: 'static, T1: 'static>(&self, old: T0, new: T1) -> bool",
		"self.__go_value.compare_exchange(old, new, std::sync::atomic::Ordering::SeqCst, std::sync::atomic::Ordering::SeqCst).is_ok()",
	} {
		if !strings.Contains(got, want) {
			t.Fatalf("atomic.Uint64 helper should include %q:\n%s", want, got)
		}
	}
}

func TestRuntimeGOMAXPROCSStubMatchesBareReturnSignature(t *testing.T) {
	var out strings.Builder
	writeRuntimeGOMAXPROCSStub(&out, externalPackageStubFunction{
		ParamCount:  1,
		ReturnTypes: []string{"i64"},
	})
	got := out.String()
	if strings.Contains(got, "Some::<i64>") || strings.Contains(got, "RefCell::new") || strings.Contains(got, "GoCell::new") {
		t.Fatalf("runtime.GOMAXPROCS stub should return bare i64 for bare signatures:\n%s", got)
	}
	if !strings.Contains(got, "pub fn g_o_m_a_x_p_r_o_c_s<T0>(_arg0: T0) -> i64") ||
		!strings.Contains(got, "std::thread::available_parallelism()") {
		t.Fatalf("runtime.GOMAXPROCS stub should preserve the runtime fallback body:\n%s", got)
	}
}

func TestRuntimeGOROOTStubUsesHostGoRoot(t *testing.T) {
	var out strings.Builder
	writeRuntimeGOROOTStub(&out, externalPackageStubFunction{
		ReturnTypes: []string{wrappedExternalStubType("String")},
	})
	got := out.String()
	if strings.Contains(got, "generic stub function body has no implementation") {
		t.Fatalf("runtime.GOROOT should not use the generic stub panic:\n%s", got)
	}
	for _, want := range []string{
		"pub fn g_o_r_o_o_t() -> " + wrappedExternalStubType("String"),
		"std::sync::OnceLock<String>",
		"std::env::var(\"GOROOT\")",
		"std::process::Command::new(\"go\")",
		".args([\"env\", \"GOROOT\"])",
	} {
		if !strings.Contains(got, want) {
			t.Fatalf("missing %q in:\n%s", want, got)
		}
	}
}

func TestIoWriterWriteBytesBridgePointsAtRegistry(t *testing.T) {
	var out strings.Builder
	writeIoWriterStub(&out)
	got := out.String()
	for _, want := range []string{
		"io_Writer.__go_write_bytes bridge: unsupported concrete receiver",
		"docs/bridge_debt.md#io-writer-trait-bridging",
	} {
		if !strings.Contains(got, want) {
			t.Fatalf("io.Writer bridge panic should include %q:\n%s", want, got)
		}
	}
}

func TestFsDirEntryStubImplementsTypeMethod(t *testing.T) {
	var out strings.Builder
	writeFsDirEntryStub(&out, "fs_DirEntry", map[string]externalTypeStubMethod{
		"r#type": {ReturnTypes: []string{wrappedExternalStubType("fs_FileMode")}},
	})
	got := out.String()
	for _, want := range []string{
		"pub fn r#type(&self) -> " + wrappedExternalStubType("fs_FileMode"),
		"fs_FileMode(1u32 << 31)",
		"fs_FileMode(0)",
	} {
		if !strings.Contains(got, want) {
			t.Fatalf("fs.DirEntry Type shim should include %q:\n%s", want, got)
		}
	}
}

func TestFsFileInfoStubImplementsModeMethod(t *testing.T) {
	var out strings.Builder
	writeFsFileInfoStub(&out, "fs_FileInfo", map[string]externalTypeStubMethod{
		"mode": {ReturnTypes: []string{wrappedExternalStubType("fs_FileMode")}},
	})
	got := out.String()
	if strings.Contains(got, "generic stub method body has no implementation") {
		t.Fatalf("fs.FileInfo Mode shim should not use the generic method panic:\n%s", got)
	}
	for _, want := range []string{
		"pub fn mode(&self) -> " + wrappedExternalStubType("fs_FileMode"),
		"fs_FileMode(1u32 << 31)",
		"fs_FileMode(0)",
	} {
		if !strings.Contains(got, want) {
			t.Fatalf("fs.FileInfo Mode shim should include %q:\n%s", want, got)
		}
	}
}

func TestFsFileModeStubImplementsIsDirMethod(t *testing.T) {
	got := generateExternalStubs(
		map[string]bool{"fs_FileMode": true},
		nil,
		map[string]string{"fs_FileMode": "u32"},
		nil,
		nil,
		map[string]map[string]externalTypeStubMethod{
			"fs_FileMode": {
				"is_dir": {ReturnTypes: []string{"bool"}},
			},
		},
		nil,
		nil,
	)
	if strings.Contains(got, "generic stub method body has no implementation") {
		t.Fatalf("fs.FileMode IsDir shim should not use the generic method panic:\n%s", got)
	}
	for _, want := range []string{
		"pub fn is_dir(&self) -> bool",
		"(self.0 & (1u32 << 31)) != 0",
	} {
		if !strings.Contains(got, want) {
			t.Fatalf("fs.FileMode IsDir shim should include %q:\n%s", want, got)
		}
	}
}

func TestFsFileModeStubImplementsPermMethod(t *testing.T) {
	got := generateExternalStubs(
		map[string]bool{"fs_FileMode": true},
		nil,
		map[string]string{"fs_FileMode": "u32"},
		nil,
		nil,
		map[string]map[string]externalTypeStubMethod{
			"fs_FileMode": {
				"perm": {ReturnTypes: []string{wrappedExternalStubType("fs_FileMode")}},
			},
		},
		nil,
		nil,
	)
	if strings.Contains(got, "generic stub method body has no implementation") {
		t.Fatalf("fs.FileMode Perm shim should not use the generic method panic:\n%s", got)
	}
	for _, want := range []string{
		"pub fn perm(&self) -> " + wrappedExternalStubType("fs_FileMode"),
		"fs_FileMode(self.0 & 0o777)",
	} {
		if !strings.Contains(got, want) {
			t.Fatalf("fs.FileMode Perm shim should include %q:\n%s", want, got)
		}
	}
}

func TestExecCmdStubImplementsEnvironMethod(t *testing.T) {
	var out strings.Builder
	writeExecCmdTypeStub(&out, nil, nil)
	got := out.String()
	for _, want := range []string{
		"pub fn environ(&self) -> ",
		"std::env::vars().map(|(__k, __v)| format!(\"{}={}\", __k, __v)).collect()",
		"env.extend(cmd_env.iter().cloned())",
	} {
		if !strings.Contains(got, want) {
			t.Fatalf("exec.Cmd Environ shim should include %q:\n%s", want, got)
		}
	}
}

func TestExecLookPathStubSearchesHostPath(t *testing.T) {
	var out strings.Builder
	writeExecLookPathStub(&out, externalPackageStubFunction{
		ParamCount: 1,
		ReturnTypes: []string{
			wrappedExternalStubType("String"),
			wrappedExternalStubType(rustErrorPayloadTypeFor("std::error::Error", NeedsConcurrentWrapper())),
		},
	})
	got := out.String()
	for _, want := range []string{
		"pub fn look_path<T0: GoStringArg>",
		"std::env::var_os(\"PATH\")",
		"file.as_bytes().contains(&b'/')",
		"std::vec::Vec<(std::path::PathBuf, bool)>",
		"std::vec![(file_path, false)]",
		"if path.is_empty() { return std::vec![]; }",
		"std::env::split_paths(&path)",
		"clean_path(dir.join(&file))",
		"std::path::Component::ParentDir",
		"let relative = !dir.is_absolute()",
		"std::fs::metadata(&candidate)",
		"faccessat(-100, path.as_ptr(), 1, 0x200)",
		"if errno != 1 && errno != 38",
		"std::os::unix::fs::PermissionsExt",
		"mode() & 0o111",
		"let Some(candidate_text) = candidate.to_str()",
		"cannot run executable found relative to current directory",
		"executable file not found",
	} {
		if !strings.Contains(got, want) {
			t.Fatalf("exec.LookPath stub should include %q:\n%s", want, got)
		}
	}
}

func TestAliasedExecLookPathStubIncludesStringCoercion(t *testing.T) {
	got := generateExternalStubs(
		nil, nil, nil, nil, nil, nil, nil,
		map[string]*externalPackageStub{
			"runner": {
				Functions: map[string]externalPackageStubFunction{
					"look_path": {ParamCount: 1, ReturnTypes: []string{wrappedExternalStubType("String"), wrappedExternalStubType(rustErrorPayloadType())}},
				},
			},
		},
	)
	if !strings.Contains(got, "pub mod runner") || !strings.Contains(got, "pub trait GoStringArg") || !strings.Contains(got, "pub fn look_path<T0: GoStringArg>") {
		t.Fatalf("aliased os/exec LookPath stub must include its string coercion trait:\n%s", got)
	}
}

func TestExecCmdStubImplementsStderrPipeMethod(t *testing.T) {
	var out strings.Builder
	writeExecCmdTypeStub(&out, nil, map[string]externalTypeStubMethod{
		"stderr_pipe": {
			ReturnTypes: []string{
				wrappedExternalStubType("io_ReadCloser"),
				wrappedExternalStubType(externalStubErrorInnerType()),
			},
		},
	})
	got := out.String()
	for _, want := range []string{
		"pub fn stderr_pipe(&mut self) -> ",
		"let file = os_File::default();",
		"io_ReadCloser::__go_from(file)",
	} {
		if !strings.Contains(got, want) {
			t.Fatalf("exec.Cmd StderrPipe shim should include %q:\n%s", want, got)
		}
	}

	got = generateExternalStubs(
		map[string]bool{"exec_Cmd": true},
		nil, nil, nil, nil,
		map[string]map[string]externalTypeStubMethod{
			"exec_Cmd": {
				"stderr_pipe": {
					ReturnTypes: []string{
						wrappedExternalStubType("io_ReadCloser"),
						wrappedExternalStubType(externalStubErrorInnerType()),
					},
				},
			},
		},
		nil, nil,
	)
	if !strings.Contains(got, "pub struct os_File") {
		t.Fatalf("exec.Cmd StderrPipe shim should emit its os.File backing type:\n%s", got)
	}
}

func TestOsFileStubImplementsReadAtMethod(t *testing.T) {
	var out strings.Builder
	writeOsFileStub(&out)
	got := out.String()
	for _, want := range []string{
		"pub fn read_at<T0: 'static, T1: 'static>",
		"let offset =",
		"target[..__done].copy_from_slice(&data[start..start + __done]);",
	} {
		if !strings.Contains(got, want) {
			t.Fatalf("os.File ReadAt shim should include %q:\n%s", want, got)
		}
	}
}

func TestOsGetenvStubUsesHostEnv(t *testing.T) {
	var out strings.Builder
	writeOsPackageStub(&out, &externalPackageStub{
		Functions: map[string]externalPackageStubFunction{
			"getenv": {
				ParamCount:  1,
				ReturnTypes: []string{wrappedExternalStubType("String")},
			},
		},
	}, nil)
	got := out.String()
	if strings.Contains(got, "generic stub function body has no implementation") {
		t.Fatalf("os.Getenv should not use the generic stub panic:\n%s", got)
	}
	for _, want := range []string{
		"std::env::var(key).unwrap_or_default()",
		"&dyn std::any::Any",
		"downcast_ref::<" + wrappedExternalStubType("String") + ">",
		externalStubBorrowExpr("v") + ".as_ref().cloned().unwrap_or_default()",
		"os.Getenv bridge: expected string argument",
	} {
		if !strings.Contains(got, want) {
			t.Fatalf("os.Getenv shim should include %q:\n%s", want, got)
		}
	}
}

func TestOsGetwdStubUsesCurrentDir(t *testing.T) {
	var out strings.Builder
	writeOsPackageStub(&out, &externalPackageStub{
		Functions: map[string]externalPackageStubFunction{
			"getwd": {
				ReturnTypes: []string{
					wrappedExternalStubType("String"),
					wrappedExternalStubType(externalStubErrorInnerType()),
				},
			},
		},
	}, nil)
	got := out.String()
	if strings.Contains(got, "generic stub function body has no implementation") {
		t.Fatalf("os.Getwd should not use the generic stub panic:\n%s", got)
	}
	for _, want := range []string{
		"std::env::current_dir()",
		"path.to_string_lossy().into_owned()",
		"String::new()",
		"io_error(err)",
	} {
		if !strings.Contains(got, want) {
			t.Fatalf("os.Getwd shim should include %q:\n%s", want, got)
		}
	}
}

func TestOsExecutableStubUsesCurrentExe(t *testing.T) {
	var out strings.Builder
	writeOsPackageStub(&out, &externalPackageStub{
		Functions: map[string]externalPackageStubFunction{
			"executable": {
				ReturnTypes: []string{
					wrappedExternalStubType("String"),
					wrappedExternalStubType(rustErrorPayloadTypeFor("std::error::Error", NeedsConcurrentWrapper())),
				},
			},
		},
	}, nil)
	got := out.String()
	if strings.Contains(got, "generic stub function body has no implementation") {
		t.Fatalf("os.Executable should not use the generic stub panic:\n%s", got)
	}
	for _, want := range []string{
		"pub fn executable()",
		"std::env::current_exe()",
		"path.to_string_lossy().into_owned()",
		"io_error(err)",
	} {
		if !strings.Contains(got, want) {
			t.Fatalf("os.Executable shim should include %q:\n%s", want, got)
		}
	}
}

func TestOsHostnameStubUsesHostRuntime(t *testing.T) {
	var out strings.Builder
	writeOsPackageStub(&out, &externalPackageStub{
		Functions: map[string]externalPackageStubFunction{
			"hostname": {
				ReturnTypes: []string{
					wrappedExternalStubType("String"),
					wrappedExternalStubType(rustErrorPayloadTypeFor("std::error::Error", NeedsConcurrentWrapper())),
				},
			},
		},
	}, nil)
	got := out.String()
	if strings.Contains(got, "generic stub function body has no implementation") {
		t.Fatalf("os.Hostname should not use the generic stub panic:\n%s", got)
	}
	for _, want := range []string{
		"pub fn hostname()",
		"std::env::var(\"COMPUTERNAME\")",
		"std::fs::read(\"/proc/sys/kernel/hostname\")",
		"std::process::Command::new(\"hostname\").output()",
		"while matches!(bytes.last(), Some(b'\\n' | b'\\r'))",
		"String::from_utf8(bytes)",
		"std::io::ErrorKind::InvalidData",
	} {
		if !strings.Contains(got, want) {
			t.Fatalf("os.Hostname shim should include %q:\n%s", want, got)
		}
	}
}

func TestOsIsPathSeparatorStubUsesHostPathRules(t *testing.T) {
	var out strings.Builder
	writeOsPackageStub(&out, &externalPackageStub{
		Functions: map[string]externalPackageStubFunction{
			"is_path_separator": {
				ParamCount:  1,
				ReturnTypes: []string{"bool"},
			},
		},
	}, nil)
	got := out.String()
	if strings.Contains(got, "generic stub function body has no implementation") {
		t.Fatalf("os.IsPathSeparator should not use the generic stub panic:\n%s", got)
	}
	for _, want := range []string{
		"downcast_ref::<u8>()",
		"downcast_ref::<" + wrappedExternalStubType("u8") + ">",
		"#[cfg(windows)]",
		"c == b'/'",
	} {
		if !strings.Contains(got, want) {
			t.Fatalf("os.IsPathSeparator shim should include %q:\n%s", want, got)
		}
	}
}

func TestOsLstatStubUsesSymlinkMetadata(t *testing.T) {
	var out strings.Builder
	writeOsPackageStub(&out, &externalPackageStub{
		Functions: map[string]externalPackageStubFunction{
			"lstat": {
				ParamCount: 1,
				ReturnTypes: []string{
					wrappedExternalStubType("fs_FileInfo"),
					wrappedExternalStubType(externalStubErrorInnerType()),
				},
			},
		},
	}, nil)
	got := out.String()
	if strings.Contains(got, "generic stub function body has no implementation") {
		t.Fatalf("os.Lstat should not use the generic stub panic:\n%s", got)
	}
	for _, want := range []string{
		"std::fs::symlink_metadata(&path)",
		"fs_FileInfo { name, is_dir: metadata.is_dir(), size: metadata.len() as i64, mod_time: metadata.modified()",
		"fs_FileInfo::default()",
		"io_error(err)",
	} {
		if !strings.Contains(got, want) {
			t.Fatalf("os.Lstat shim should include %q:\n%s", want, got)
		}
	}
}

func TestOsOpenStubReadsFileBytes(t *testing.T) {
	var out strings.Builder
	writeOsPackageStub(&out, &externalPackageStub{
		Functions: map[string]externalPackageStubFunction{
			"open": {
				ParamCount: 1,
				ReturnTypes: []string{
					wrappedExternalStubType("os_File"),
					wrappedExternalStubType(externalStubErrorInnerType()),
				},
			},
		},
	}, nil)
	got := out.String()
	if strings.Contains(got, "generic stub function body has no implementation") {
		t.Fatalf("os.Open should not use the generic stub panic:\n%s", got)
	}
	for _, want := range []string{
		"std::fs::read(&path)",
		"os_File { __go_data: std::sync::Arc::new(std::sync::Mutex::new(data))",
		"None::<os_File>",
		"path_error(\"open\", path, err)",
	} {
		if !strings.Contains(got, want) {
			t.Fatalf("os.Open shim should include %q:\n%s", want, got)
		}
	}
}

func TestOsReadDirStubDoesNotEmitOpenOnlyPathErrorHelper(t *testing.T) {
	var out strings.Builder
	writeOsPackageStub(&out, &externalPackageStub{
		Functions: map[string]externalPackageStubFunction{
			"read_dir": {
				ParamCount: 1,
				ReturnTypes: []string{
					wrappedExternalStubType("[]fs_DirEntry"),
					wrappedExternalStubType(externalStubErrorInnerType()),
				},
			},
		},
	}, nil)
	got := out.String()
	if strings.Contains(got, "fn path_error(") || strings.Contains(got, "fs_PathError {") {
		t.Fatalf("os.ReadDir without os.Open must not emit the open-only PathError helper:\n%s", got)
	}
}

func TestOsOpenStubEmitsConcretePathError(t *testing.T) {
	got := generateExternalStubsForPackage(
		map[string]bool{},
		map[string]bool{},
		map[string]string{},
		map[string]string{},
		map[string]map[string]string{},
		map[string]map[string]externalTypeStubMethod{},
		map[string]map[string]bool{},
		map[string]*externalPackageStub{
			"fs": {
				Variables: map[string]string{
					"ErrNotExist": wrappedExternalStubType(externalStubErrorInnerType()),
				},
			},
			"os": {
				Functions: map[string]externalPackageStubFunction{
					"open": {
						ParamCount: 1,
						ReturnTypes: []string{
							wrappedExternalStubType("os_File"),
							wrappedExternalStubType(externalStubErrorInnerType()),
						},
					},
				},
			},
		},
		false,
	)
	for _, want := range []string{
		"pub struct fs_PathError",
		"impl std::error::Error for fs_PathError",
		"pub fn unwrap(&self)",
		"path_error(\"open\", path, err)",
		"std::io::ErrorKind::NotFound",
	} {
		if !strings.Contains(got, want) {
			t.Fatalf("os.Open concrete error support should include %q:\n%s", want, got)
		}
	}
}

func TestIoReadCloserCloseDispatchesToOsFile(t *testing.T) {
	var out strings.Builder
	writeExternalInterfaceStub(&out, "io_ReadCloser", map[string]externalTypeStubMethod{
		"close": {
			ReturnTypes: []string{
				wrappedExternalStubType(externalStubErrorInnerType()),
			},
		},
	})
	got := out.String()
	if strings.Contains(got, "generic stub method body has no implementation") {
		t.Fatalf("io.ReadCloser Close should not use the generic stub panic:\n%s", got)
	}
	for _, want := range []string{
		"if let Some(file) = self.downcast_ref::<os_File>()",
		"return file.close();",
		"unsupported concrete receiver",
	} {
		if !strings.Contains(got, want) {
			t.Fatalf("io.ReadCloser Close shim should include %q:\n%s", want, got)
		}
	}
}

func TestAstInterfacesCarrySourcePositions(t *testing.T) {
	var out strings.Builder
	writeExternalInterfaceStub(&out, "ast_Expr", map[string]externalTypeStubMethod{
		"pos": {ReturnTypes: []string{"Arc<GoCell<Option<token_Pos>>>"}},
	})
	got := out.String()
	for _, want := range []string{
		"pub __go_pos: i32",
		"pub fn __go_from_with_pos",
		"__go_pos: pos",
		"Arc::new(GoCell::new(Some(token_Pos(self.__go_pos))))",
	} {
		if !strings.Contains(got, want) {
			t.Fatalf("ast interface stub should carry source position %q:\n%s", want, got)
		}
	}
}

func TestTokenPosIsValidStubIsRetired(t *testing.T) {
	got := generateExternalStubs(
		map[string]bool{"token_Pos": true},
		nil, nil, nil, nil,
		map[string]map[string]externalTypeStubMethod{
			"token_Pos": {
				"is_valid": {
					ReturnTypes: []string{"Arc<GoCell<Option<bool>>>"},
				},
			},
		},
		nil, nil,
	)
	for _, unwanted := range []string{
		"pub fn is_valid",
		"Some(self.0 != 0)",
	} {
		if strings.Contains(got, unwanted) {
			t.Fatalf("token.Pos.IsValid external stub must be retired; found %q:\n%s", unwanted, got)
		}
	}
}

func TestTypesTermBridgeIsRetired(t *testing.T) {
	got := generateExternalStubs(
		map[string]bool{"types_Term": true},
		nil, nil, nil, nil,
		map[string]map[string]externalTypeStubMethod{
			"types_Term": {
				"r#type": {
					ReturnTypes: []string{"Arc<GoCell<Option<types_Type>>>"},
				},
				"tilde": {
					ReturnTypes: []string{"Arc<GoCell<Option<bool>>>"},
				},
			},
		},
		nil,
		map[string]*externalPackageStub{
			"types": {
				Functions: map[string]externalPackageStubFunction{
					"new_term": {
						ParamCount:  2,
						ReturnTypes: []string{"Arc<GoCell<Option<types_Term>>>"},
					},
				},
			},
		},
	)
	for _, unwanted := range []string{
		"types_Term",
		"GoTypesTypeArg",
		"__go_into_types_type_arg",
		"pub fn new_term",
	} {
		if strings.Contains(got, unwanted) {
			t.Fatalf("go/types.Term external bridge must be retired; found %q:\n%s", unwanted, got)
		}
	}
}

func TestTypesTupleNameParamConstructorBridgesAreRetired(t *testing.T) {
	got := generateExternalStubs(
		map[string]bool{
			"types_Tuple":     true,
			"types_TypeName":  true,
			"types_TypeParam": true,
		},
		nil, nil, nil, nil,
		map[string]map[string]externalTypeStubMethod{
			"types_Tuple": {
				"len": {
					ReturnTypes: []string{"Arc<GoCell<Option<i32>>>"},
				},
			},
			"types_TypeName": {
				"name": {
					ReturnTypes: []string{"Arc<GoCell<Option<String>>>"},
				},
			},
			"types_TypeParam": {
				"obj": {
					ReturnTypes: []string{"Arc<GoCell<Option<types_TypeName>>>"},
				},
			},
		},
		nil,
		map[string]*externalPackageStub{
			"types": {
				Functions: map[string]externalPackageStubFunction{
					"new_tuple": {
						ParamCount:  1,
						ReturnTypes: []string{"Arc<GoCell<Option<types_Tuple>>>"},
					},
					"new_type_name": {
						ParamCount:  4,
						ReturnTypes: []string{"Arc<GoCell<Option<types_TypeName>>>"},
					},
					"new_type_param": {
						ParamCount:  2,
						ReturnTypes: []string{"Arc<GoCell<Option<types_TypeParam>>>"},
					},
				},
			},
		},
	)
	for _, unwanted := range []string{
		"pub fn new_tuple",
		"pub fn new_type_name",
		"pub fn new_type_param",
		"__go_len",
		"self.__go_len",
		"types_Type::__go_from(self.clone())",
		"__go_obj",
		"__go_constraint",
		"__go_type",
		"__go_string",
		"self.__go_name",
		"GoTypesTupleArgs",
		"GoTypesTokenPosArg",
		"GoTypesPackageArg",
		"GoTypesOptionalTypeArg",
		"GoTypesStringArg",
		"GoTypesTypeNameArg",
		"types.NewTypeParam bridge",
	} {
		if strings.Contains(got, unwanted) {
			t.Fatalf("go/types constructor external bridge must be retired; found %q:\n%s", unwanted, got)
		}
	}
	for _, want := range []string{
		"pub struct types_Tuple",
		"pub struct types_TypeName",
		"pub struct types_TypeParam",
	} {
		if !strings.Contains(got, want) {
			t.Fatalf("retiring constructors must not remove external type identity %q:\n%s", want, got)
		}
	}
}

func TestTypesBasicBehaviorShimIsRetired(t *testing.T) {
	got := generateExternalStubs(
		map[string]bool{
			"types_Basic":     true,
			"types_BasicInfo": true,
			"types_BasicKind": true,
		},
		nil,
		map[string]string{
			"types_BasicInfo": "i32",
			"types_BasicKind": "i32",
		},
		nil, nil,
		map[string]map[string]externalTypeStubMethod{
			"types_Basic": {
				"info": {
					ReturnTypes: []string{"Arc<GoCell<Option<types_BasicInfo>>>"},
				},
				"kind": {
					ReturnTypes: []string{"Arc<GoCell<Option<types_BasicKind>>>"},
				},
				"name": {
					ReturnTypes: []string{"Arc<GoCell<Option<String>>>"},
				},
			},
		},
		nil, nil,
	)
	for _, unwanted := range []string{
		"pub struct types_Basic {",
		"__go_kind",
		"__go_info",
		"__go_name",
		"self.__go_kind",
		"self.__go_info",
		"self.__go_name",
	} {
		if strings.Contains(got, unwanted) {
			t.Fatalf("go/types.Basic external behavior shim must be retired; found %q:\n%s", unwanted, got)
		}
	}
	for _, want := range []string{
		"pub struct types_Basic;",
		"types_Basic.kind bridge: generic stub method body has no implementation",
		"types_Basic.info bridge: generic stub method body has no implementation",
		"types_Basic.name bridge: generic stub method body has no implementation",
	} {
		if !strings.Contains(got, want) {
			t.Fatalf("retiring Basic behavior must keep loud placeholder %q:\n%s", want, got)
		}
	}
}

func TestTokenTokenBehaviorShimIsRetired(t *testing.T) {
	got := generateExternalStubs(
		map[string]bool{"token_Token": true},
		nil,
		map[string]string{"token_Token": "i32"},
		nil, nil,
		map[string]map[string]externalTypeStubMethod{
			"token_Token": {
				"string": {
					ReturnTypes: []string{"Arc<GoCell<Option<String>>>"},
				},
			},
		},
		nil, nil,
	)
	for _, unwanted := range []string{
		"token_string_value",
		`"func"`,
		`"ILLEGAL"`,
	} {
		if strings.Contains(got, unwanted) {
			t.Fatalf("go/token.Token external behavior shim must be retired; found %q:\n%s", unwanted, got)
		}
	}
	for _, want := range []string{
		"pub struct token_Token(pub i32);",
		`write!(f, "<token_Token>")`,
		"token_Token.string bridge: generic stub method body has no implementation",
	} {
		if !strings.Contains(got, want) {
			t.Fatalf("retiring Token behavior must keep loud placeholder %q:\n%s", want, got)
		}
	}
}

func TestAstNewIdentBehaviorShimIsRetired(t *testing.T) {
	got := generateExternalStubs(
		map[string]bool{"ast_Ident": true},
		nil, nil, nil,
		map[string]map[string]string{
			"ast_Ident": {
				"name": "Arc<GoCell<Option<String>>>",
			},
		},
		nil, nil,
		map[string]*externalPackageStub{
			"ast": {
				Functions: map[string]externalPackageStubFunction{
					"new_ident": {
						ParamCount:  1,
						ReturnTypes: []string{"Arc<GoCell<Option<ast_Ident>>>"},
					},
				},
			},
		},
	)
	for _, unwanted := range []string{
		"GoStringArg>(_arg0",
		"ast_Ident { name:",
		"_arg0.into_go_string()",
	} {
		if strings.Contains(got, unwanted) {
			t.Fatalf("ast.NewIdent external behavior shim must be retired; found %q:\n%s", unwanted, got)
		}
	}
	for _, want := range []string{
		"pub struct ast_Ident",
		"pub fn new_ident<T0>(_arg0: T0) -> Arc<GoCell<Option<ast_Ident>>>",
		"new_ident bridge: generic stub function body has no implementation",
	} {
		if !strings.Contains(got, want) {
			t.Fatalf("retiring ast.NewIdent behavior must keep loud placeholder %q:\n%s", want, got)
		}
	}
}

func TestAstInspectBehaviorShimIsRetired(t *testing.T) {
	got := generateExternalStubs(
		map[string]bool{"ast_Node": true},
		map[string]bool{"ast_Node": true},
		nil, nil, nil, nil, nil,
		map[string]*externalPackageStub{
			"ast": {
				Functions: map[string]externalPackageStubFunction{
					"inspect": {
						ParamCount: 2,
					},
				},
			},
		},
	)
	for _, unwanted := range []string{
		"InspectRoot",
		"visit_node",
		"call_inspect_callback",
	} {
		if strings.Contains(got, unwanted) {
			t.Fatalf("ast.Inspect external behavior shim must be retired; found %q:\n%s", unwanted, got)
		}
	}
	for _, want := range []string{
		"pub fn inspect<T0, T1>(_arg0: T0, _arg1: T1)",
		"inspect bridge: generic stub function body has no implementation",
	} {
		if !strings.Contains(got, want) {
			t.Fatalf("retiring ast.Inspect behavior must keep loud placeholder %q:\n%s", want, got)
		}
	}
}

func TestParserPackageBehaviorShimsAreRetired(t *testing.T) {
	got := generateExternalStubs(
		map[string]bool{"ast_File": true},
		nil,
		map[string]string{"parser_Mode": "i32"},
		nil, nil, nil, nil,
		map[string]*externalPackageStub{
			"parser": {
				Constants: map[string]string{
					"S_K_I_P_OBJECT_RESOLUTION": "parser_Mode",
				},
				Functions: map[string]externalPackageStubFunction{
					"parse_file": {
						ParamCount: 4,
						ReturnTypes: []string{
							"Arc<GoCell<Option<ast_File>>>",
							"Arc<GoCell<Option<Box<dyn StdError + Send + Sync>>>>",
						},
					},
				},
			},
		},
	)
	for _, unwanted := range []string{
		"GoParserFilenameArg",
		"GoParserSourceArg",
		"go_parser_",
		"gosyn::",
		"ast_EmptyStmt",
	} {
		if strings.Contains(got, unwanted) {
			t.Fatalf("parser external behavior shims must be retired; found %q:\n%s", unwanted, got)
		}
	}
	for _, want := range []string{
		"pub const S_K_I_P_OBJECT_RESOLUTION: parser_Mode",
		"pub fn parse_file<T0, T1, T2, T3>(_arg0: T0, _arg1: T1, _arg2: T2, _arg3: T3) -> (Arc<GoCell<Option<ast_File>>>, Arc<GoCell<Option<Box<dyn StdError + Send + Sync>>>>)",
		"parse_file bridge: generic stub function body has no implementation",
	} {
		if !strings.Contains(got, want) {
			t.Fatalf("retiring parser behavior must keep generic placeholder %q:\n%s", want, got)
		}
	}
}

func TestTypesNewPointerBridgeIsRetired(t *testing.T) {
	got := generateExternalStubs(
		map[string]bool{"types_Pointer": true},
		nil, nil, nil, nil,
		nil, nil,
		map[string]*externalPackageStub{
			"types": {
				Functions: map[string]externalPackageStubFunction{
					"new_pointer": {
						ParamCount:  1,
						ReturnTypes: []string{"Arc<GoCell<Option<types_Pointer>>>"},
					},
				},
			},
		},
	)
	if strings.Contains(got, "pub fn new_pointer") {
		t.Fatalf("go/types.NewPointer external package-function bridge must be retired:\n%s", got)
	}
	if !strings.Contains(got, "pub struct types_Pointer") {
		t.Fatalf("retiring NewPointer must not remove external pointer type identity:\n%s", got)
	}
}

func TestTypesNewPackageCheckerBridgesAreRetired(t *testing.T) {
	got := generateExternalStubs(
		map[string]bool{
			"types_Checker": true,
			"types_Info":    true,
			"types_Package": true,
		},
		nil, nil, nil, nil,
		nil, nil,
		map[string]*externalPackageStub{
			"types": {
				Functions: map[string]externalPackageStubFunction{
					"new_package": {
						ParamCount:  2,
						ReturnTypes: []string{"Arc<GoCell<Option<types_Package>>>"},
					},
					"new_checker": {
						ParamCount:  4,
						ReturnTypes: []string{"Arc<GoCell<Option<types_Checker>>>"},
					},
				},
			},
		},
	)
	for _, unwanted := range []string{
		"pub fn new_package",
		"pub fn new_checker",
		"new_package bridge",
		"new_checker bridge",
	} {
		if strings.Contains(got, unwanted) {
			t.Fatalf("go/types NewPackage/NewChecker external package-function bridges must be retired; found %q:\n%s", unwanted, got)
		}
	}
	for _, want := range []string{
		"pub struct types_Checker",
		"pub struct types_Info",
		"pub struct types_Package",
	} {
		if !strings.Contains(got, want) {
			t.Fatalf("retiring NewPackage/NewChecker must not remove external type identity %q:\n%s", want, got)
		}
	}
}

func TestTypesCheckerFilesStubIsRetired(t *testing.T) {
	got := generateExternalStubs(
		map[string]bool{"types_Checker": true},
		nil, nil, nil, nil,
		map[string]map[string]externalTypeStubMethod{
			"types_Checker": {
				"files": {
					ParamCount:  1,
					ReturnTypes: []string{"Arc<GoCell<Option<Box<dyn StdError + Send + Sync>>>>"},
				},
			},
		},
		nil, nil,
	)
	for _, unwanted := range []string{"pub fn files", "__go_types_checker_files"} {
		if strings.Contains(got, unwanted) {
			t.Fatalf("types.Checker Files should use source-transpiled go/types, not an external stub method; found %q:\n%s", unwanted, got)
		}
	}
}

func TestTypesTypeStringUnderlyingBridgeMethodsAreRetired(t *testing.T) {
	got := generateExternalStubs(
		map[string]bool{"types_Type": true},
		map[string]bool{"types_Type": true},
		nil, nil, nil,
		map[string]map[string]externalTypeStubMethod{
			"types_Type": {
				"string": {
					ReturnTypes: []string{"Arc<GoCell<Option<String>>>"},
				},
				"underlying": {
					ReturnTypes: []string{"Arc<GoCell<Option<types_Type>>>"},
				},
			},
		},
		nil, nil,
	)
	for _, unwanted := range []string{
		"pub fn string",
		"pub fn underlying",
		"types.Type.String() bridge",
		"types.Type.Underlying() bridge",
		"downcast_ref::<types_Basic>",
	} {
		if strings.Contains(got, unwanted) {
			t.Fatalf("types.Type String/Underlying external bridge must be retired; found %q:\n%s", unwanted, got)
		}
	}
}

// TestBridgeDebtRegistryCoversAllShims is the tripwire that enforces
// AGENTS.md → "Strategy: Transpile stdlib, don't bridge it". Every
// `// TEMPORARY:` comment in external_type_stubs.go must have a matching
// row in docs/bridge_debt.md. Adding a shim without a row, or removing a
// row without removing the shim, fails this test.
//
// To make this test pass when you legitimately need to add a shim, edit
// docs/bridge_debt.md *first* and add a row that names the Go symbol, the
// transpiler gap, and a fixture. The shim code goes in after. See AGENTS.md
// for the full checklist.
func TestBridgeDebtRegistryCoversAllShims(t *testing.T) {
	stubsPath := "external_type_stubs.go"
	registryPath := filepath.Join("..", "docs", "bridge_debt.md")

	stubsBytes, err := os.ReadFile(stubsPath)
	if err != nil {
		t.Fatalf("read %s: %v", stubsPath, err)
	}
	registryBytes, err := os.ReadFile(registryPath)
	if err != nil {
		t.Fatalf("read %s: %v", registryPath, err)
	}

	shimLines := []int{}
	for i, line := range strings.Split(string(stubsBytes), "\n") {
		if strings.HasPrefix(strings.TrimSpace(line), "// TEMPORARY:") {
			shimLines = append(shimLines, i+1)
		}
	}

	registry := string(registryBytes)
	shimsHeader := "## Shims"
	idx := strings.Index(registry, shimsHeader)
	if idx < 0 {
		t.Fatalf("%s is missing the %q section that holds shim rows", registryPath, shimsHeader)
	}
	registryRowCount := 0
	for _, line := range strings.Split(registry[idx+len(shimsHeader):], "\n") {
		if strings.HasPrefix(line, "### ") {
			registryRowCount++
		}
	}

	if len(shimLines) != registryRowCount {
		t.Fatalf(`bridge debt drift detected.

%s has %d `+"`// TEMPORARY:`"+` shim comments (lines: %v).
%s has %d level-3 rows under %q.

Every shim must have a registry row. See AGENTS.md → "Strategy: Transpile
stdlib, don't bridge it". To resolve:

- If you added a shim: add a row to %s first, then re-run this test.
- If you deleted a shim: also delete its row.
- If you moved a shim: update its row's Location field.
`,
			stubsPath, len(shimLines), shimLines,
			registryPath, registryRowCount, shimsHeader,
			registryPath)
	}
}

// A struct that embeds one of the package's interfaces forwards the
// interface's methods to the field. Without the forwarder, Loud::name(self)
// in the impl of Animal was the trait method itself, and recursed.
func TestEmbeddedLocalInterfaceMethodsAreForwarded(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Animal interface {
	Name() string
	sound() string
}

type Dog struct{}

func (Dog) Name() string  { return "rex" }
func (Dog) sound() string { return "woof" }

type Loud struct{ Animal }

type Outer struct{ *Loud }

func main() {
	l := &Loud{Dog{}}
	o := Outer{l}
	var a Animal = o
	fmt.Println(l.Name(), o.sound(), a.Name())
}
`)

	for _, want := range []string{
		"impl Loud {\n    pub fn name(&self) -> Rc<RefCell<Option<String>>> {\n        let embedded = self.animal.clone();",
		"    pub fn sound(&self) -> Rc<RefCell<Option<String>>> {\n        let embedded = self.animal.clone();",
		"    pub fn sound(&self) -> Rc<RefCell<Option<String>>> {\n        let embedded = self.loud.clone();",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q in:\n%s", want, rust)
		}
	}
}

func TestExternalStubScalarFieldsDefaultToGoZeroValues(t *testing.T) {
	integerTypes := map[string]string{"token_Pos": "i64"}
	cases := []struct {
		fieldType string
		want      string
	}{
		{"Rc<RefCell<Option<String>>>", "Rc::new(RefCell::new(Some(String::new())))"},
		{"Arc<GoCell<Option<bool>>>", "Arc::new(GoCell::new(Some(false)))"},
		{"Rc<RefCell<Option<i64>>>", "Rc::new(RefCell::new(Some(0)))"},
		{"Rc<RefCell<Option<f64>>>", "Rc::new(RefCell::new(Some(0.0)))"},
		{"Rc<RefCell<Option<token_Pos>>>", "Rc::new(RefCell::new(Some(token_Pos::default())))"},
		{"Rc<RefCell<Option<Vec<i64>>>>", "Default::default()"},
		{"Rc<RefCell<Option<ast_Object>>>", "Default::default()"},
	}
	// go/types says name is a scalar field; a *int field has the same Rust
	// type as an int one, and stays nil.
	markExternalStubScalarField("test_ScalarZero", "name")
	for _, tc := range cases {
		if got := externalStubStructFieldDefault("test_ScalarZero", "name", tc.fieldType, integerTypes); got != tc.want {
			t.Errorf("field %s: got %q, want %q", tc.fieldType, got, tc.want)
		}
	}
	if got := externalStubStructFieldDefault("test_ScalarZero", "pid_fd", "Rc<RefCell<Option<i64>>>", integerTypes); got != "Default::default()" {
		t.Errorf("a pointer field stays nil, got %q", got)
	}
	fields := map[string]string{"name": "Rc<RefCell<Option<String>>>"}
	if !externalStubFieldsHaveScalarZero("test_ScalarZero", fields, integerTypes) {
		t.Fatalf("a string field should need the zero-value Default impl")
	}
	if externalStubFieldsHaveScalarZero("test_ScalarZero", map[string]string{"pid_fd": "Rc<RefCell<Option<i64>>>", "obj": "Rc<RefCell<Option<ast_Object>>>"}, integerTypes) {
		t.Fatalf("pointer and struct fields should keep the derived Default")
	}
	var out strings.Builder
	writeExternalStubStructDefault(&out, "test_ScalarZero", fields, integerTypes)
	if !strings.Contains(out.String(), "name: Rc::new(RefCell::new(Some(String::new())))") {
		t.Fatalf("Default impl should hold the empty string:\n%s", out.String())
	}
}

func testSentinelStub(importPath string) *externalPackageStub {
	return &externalPackageStub{
		ImportPath: importPath,
		Variables:  map[string]string{"ErrUnsupported": "Rc<RefCell<Option<Rc<dyn StdError>>>>"},
		VariableErrors: map[string]externalPackageStubVariableError{
			"ErrUnsupported": {GoName: "ErrUnsupported", PkgPath: importPath, Literal: `"unsupported operation"`},
		},
	}
}

func TestExternalErrorSentinelSharedAcrossImportAliases(t *testing.T) {
	prevDetector := GetConcurrencyDetector()
	SetConcurrencyDetector(nil)
	defer SetConcurrencyDetector(prevDetector)

	packageStubs := map[string]*externalPackageStub{
		"errors": testSentinelStub("errors"),
		"e":      testSentinelStub("errors"),
	}
	sentinels := externalErrorSentinels(packageStubs)
	if len(sentinels) != 1 {
		t.Fatalf("aliases of one package sentinel must share one entry, got %#v", sentinels)
	}
	indexA, okA := externalErrorSentinelIndex(packageStubs, "errors", packageStubs["errors"], "ErrUnsupported")
	indexB, okB := externalErrorSentinelIndex(packageStubs, "e", packageStubs["e"], "ErrUnsupported")
	if !okA || !okB || indexA != indexB {
		t.Fatalf("alias lookup indexes = %d/%v and %d/%v, want the same index", indexA, okA, indexB, okB)
	}

	pkg := NewPackageState()
	pkg.ExternalPackageStubs = packageStubs
	generated := GeneratePackageExternalStubs(pkg)
	moduleName := externalErrorSentinelModuleName(sentinels[0])
	if strings.Contains(generated, "__GO_ERROR_SENTINELS") || strings.Contains(generated, "__go_error_sentinel(") {
		t.Fatalf("sentinel support must use its dedicated module, not fixed crate-root names:\n%s", generated)
	}
	if got := strings.Count(generated, "crate::"+moduleName+"::get()"); got != 2 {
		t.Fatalf("both import aliases should call sentinel index 0, got %d calls:\n%s", got, generated)
	}
}

func TestMergedExternalStubStatesKeepSameNamedSentinelsPerImportPath(t *testing.T) {
	prevDetector := GetConcurrencyDetector()
	SetConcurrencyDetector(nil)
	defer SetConcurrencyDetector(prevDetector)

	const rustType = "Rc<RefCell<Option<Rc<dyn StdError>>>>"
	elfAccessor := externalErrorSentinelAccessorName("ErrNoSymbols", "debug/elf")
	plan9Accessor := externalErrorSentinelAccessorName("ErrNoSymbols", "debug/plan9obj")
	if elfAccessor == plan9Accessor {
		t.Fatalf("distinct import paths must use distinct sentinel accessors, got %q", elfAccessor)
	}
	stateA := NewPackageState()
	stateA.ExternalPackageStubs["e"] = &externalPackageStub{
		ImportPath: "debug/elf",
		Variables:  map[string]string{elfAccessor: rustType},
		VariableErrors: map[string]externalPackageStubVariableError{
			elfAccessor: {GoName: "ErrNoSymbols", PkgPath: "debug/elf", Literal: `"no symbol section"`},
		},
	}
	stateB := NewPackageState()
	stateB.ExternalPackageStubs["e"] = &externalPackageStub{
		ImportPath: "debug/plan9obj",
		Variables:  map[string]string{plan9Accessor: rustType},
		VariableErrors: map[string]externalPackageStubVariableError{
			plan9Accessor: {GoName: "ErrNoSymbols", PkgPath: "debug/plan9obj", Literal: `"no symbol section"`},
		},
	}

	merged := MergeExternalStubPackageStates(stateA, stateB)
	mergedAlias := merged.ExternalPackageStubs["e"]
	if len(mergedAlias.Variables) != 2 {
		t.Fatalf("merged alias e variables = %#v, want both same-named sentinel accessors", mergedAlias.Variables)
	}
	sentinels := externalErrorSentinels(merged.ExternalPackageStubs)
	if len(sentinels) != 2 {
		t.Fatalf("merged sentinels = %#v, want 2 distinct entries", sentinels)
	}
	generated := GeneratePackageExternalStubs(merged)
	for _, sentinel := range sentinels {
		if !strings.Contains(generated, "pub fn "+externalErrorSentinelAccessorName(sentinel.goName, sentinel.pkgPath)+"()") {
			t.Fatalf("merged stub should emit accessor for %s, got:\n%s", sentinel.pkgPath, generated)
		}
		if !strings.Contains(generated, "crate::"+externalErrorSentinelModuleName(sentinel)+"::get()") {
			t.Fatalf("merged stub should call registry for %s, got:\n%s", sentinel.pkgPath, generated)
		}
	}
}

func TestUnsupportedExternalErrorVariableEmitsCompileError(t *testing.T) {
	prevDetector := GetConcurrencyDetector()
	SetConcurrencyDetector(nil)
	defer SetConcurrencyDetector(prevDetector)

	rustType := wrappedExternalStubType(externalStubErrorInnerType())
	pkg := &externalPackageStub{Variables: map[string]string{"ErrClosed": rustType}}
	var out strings.Builder
	writeExternalPackageStubVariable(&out, "fs", pkg, "ErrClosed", rustType, false)
	got := out.String()
	if !strings.Contains(got, `compile_error!("external error variable fs.ErrClosed has no known value")`) {
		t.Fatalf("unsupported external error variable should fail to compile, got:\n%s", got)
	}
	if strings.Contains(got, "panic!") {
		t.Fatalf("unsupported external error variable must not compile to a runtime panic, got:\n%s", got)
	}
}

func TestUnsupportedExternalErrorVariableClassifiesSavedConcurrentState(t *testing.T) {
	t.Setenv("GO2RUST_GOCELL", "0")
	prevContext := currentContext
	prevDetector := GetConcurrencyDetector()
	SetTranspileContext(nil)
	SetConcurrencyDetector(nil)
	defer func() {
		SetTranspileContext(prevContext)
		SetConcurrencyDetector(prevDetector)
	}()

	innerType := rustErrorPayloadTypeFor("StdError", true)
	rustType := fmt.Sprintf("Arc<Mutex<Option<%s>>>", innerType)
	pkg := &externalPackageStub{Variables: map[string]string{"ErrClosed": rustType}}
	var out strings.Builder
	writeExternalPackageStubVariable(&out, "fs", pkg, "ErrClosed", rustType, true)
	got := out.String()
	if !strings.Contains(got, `compile_error!("external error variable fs.ErrClosed has no known value")`) {
		t.Fatalf("saved concurrent state should still reject unsupported errors, got:\n%s", got)
	}
}

func TestExternalStubWrappedExprUsesCallerConcurrencyMode(t *testing.T) {
	t.Setenv("GO2RUST_GOCELL", "0")
	prevContext := currentContext
	prevCD := GetConcurrencyDetector()
	SetTranspileContext(nil)
	SetConcurrencyDetector(nil)
	defer func() {
		SetTranspileContext(prevContext)
		SetConcurrencyDetector(prevCD)
	}()

	got := externalStubWrappedExprFor("usize", "0", true)
	if !strings.Contains(got, "Arc::new(Mutex::new(Some::<usize>(0)))") {
		t.Fatalf("saved concurrent state should construct Arc<Mutex>, got %q", got)
	}
}

func TestExternalStubWrappedExprUsesAliasedMutexWhenReserved(t *testing.T) {
	t.Setenv("GO2RUST_GOCELL", "0")
	prevContext := currentContext
	prevCD := GetConcurrencyDetector()
	imports := NewImportTracker()
	imports.ReserveName("Mutex")
	ctx := &TranspileContext{
		Package:                 NewPackageState(),
		File:                    NewFileState(imports, &HelperTracker{}, nil),
		Imports:                 imports,
		UsePackageExternalStubs: false,
	}
	cd := NewConcurrencyDetector()
	cd.hasGoroutines = true
	SetConcurrencyDetector(cd)
	SetTranspileContext(ctx)
	defer func() {
		SetTranspileContext(prevContext)
		SetConcurrencyDetector(prevCD)
	}()

	got := externalStubWrappedExprFor("usize", "0", true)
	if !strings.Contains(got, "Arc::new(StdMutex::new(Some::<usize>(0)))") {
		t.Fatalf("wrapped expr should construct the aliased StdMutex, got %q", got)
	}
}

func TestMultiFilePackageEmitsOneRootExternalErrorSentinelRegistry(t *testing.T) {
	tempDir := t.TempDir()
	writeTestFile(t, filepath.Join(tempDir, "go.mod"), `module example.com/mainmod

go 1.22
`)
	writeTestFile(t, filepath.Join(tempDir, "helper.go"), `package main

import "errors"

func HelperErr() error { return errors.ErrUnsupported }
`)
	writeTestFile(t, filepath.Join(tempDir, "main.go"), `package main

import "fmt"

func main() { fmt.Println(HelperErr()) }
`)

	outDir := filepath.Join(tempDir, "out")
	if err := os.MkdirAll(outDir, 0755); err != nil {
		t.Fatalf("MkdirAll: %v", err)
	}
	generator := NewProjectGenerator([]string{
		filepath.Join(tempDir, "helper.go"),
		filepath.Join(tempDir, "main.go"),
	})
	generator.SetOutputPath(outDir)
	if err := generator.Generate(); err != nil {
		t.Fatalf("Generate() error = %v", err)
	}

	sentinel := externalErrorSentinel{pkgPath: "errors", goName: "ErrUnsupported", literal: `"unsupported operation"`}
	moduleName := externalErrorSentinelModuleName(sentinel)
	helperRS := mustReadFile(t, filepath.Join(outDir, "helper.rs"))
	mainRS := mustReadFile(t, filepath.Join(outDir, "main.rs"))
	if strings.Contains(helperRS, "mod "+moduleName) {
		t.Fatalf("file-local helper.rs must not define the package sentinel registry:\n%s", helperRS)
	}
	if got := strings.Count(mainRS, "mod "+moduleName+" {"); got != 1 {
		t.Fatalf("main.rs should define sentinel registry once, got %d:\n%s", got, mainRS)
	}
	if got := strings.Count(helperRS, "crate::"+moduleName+"::get()"); got != 1 {
		t.Fatalf("helper.rs accessor should call the crate-root sentinel registry, got %d:\n%s", got, helperRS)
	}
}

func TestMergedExternalStubStatesPreserveSentinelPackagePaths(t *testing.T) {
	prevDetector := GetConcurrencyDetector()
	SetConcurrencyDetector(nil)
	defer SetConcurrencyDetector(prevDetector)

	stateA := NewPackageState()
	stateA.ExternalPackageStubs["e"] = &externalPackageStub{
		ImportPath: "errors",
		Variables:  map[string]string{"ErrUnsupported": "Rc<RefCell<Option<Rc<dyn StdError>>>>"},
		VariableErrors: map[string]externalPackageStubVariableError{
			"ErrUnsupported": {GoName: "ErrUnsupported", PkgPath: "errors", Literal: `"unsupported operation"`},
		},
	}
	stateB := NewPackageState()
	stateB.ExternalPackageStubs["e"] = &externalPackageStub{
		ImportPath: "os",
		Variables:  map[string]string{"ErrProcessDone": "Rc<RefCell<Option<Rc<dyn StdError>>>>"},
		VariableErrors: map[string]externalPackageStubVariableError{
			"ErrProcessDone": {GoName: "ErrProcessDone", PkgPath: "os", Literal: `"os: process already finished"`},
		},
	}

	merged := MergeExternalStubPackageStates(stateA, stateB)
	mergedAlias := merged.ExternalPackageStubs["e"]
	if mergedAlias == nil {
		t.Fatalf("merged alias e stub missing")
	}
	errorsSentinel, ok := externalErrorSentinelForVariable("e", mergedAlias, "ErrUnsupported")
	if !ok || errorsSentinel.pkgPath != "errors" {
		t.Fatalf("ErrUnsupported sentinel = %#v, %v; want errors path", errorsSentinel, ok)
	}
	osSentinel, ok := externalErrorSentinelForVariable("e", mergedAlias, "ErrProcessDone")
	if !ok || osSentinel.pkgPath != "os" {
		t.Fatalf("ErrProcessDone sentinel = %#v, %v; want os path", osSentinel, ok)
	}
	sentinels := externalErrorSentinels(merged.ExternalPackageStubs)
	if len(sentinels) != 2 {
		t.Fatalf("merged sentinels = %#v, want 2 distinct entries", sentinels)
	}
	generated := GeneratePackageExternalStubs(merged)
	for _, sentinel := range []externalErrorSentinel{errorsSentinel, osSentinel} {
		moduleName := externalErrorSentinelModuleName(sentinel)
		if !strings.Contains(generated, "crate::"+moduleName+"::get()") {
			t.Fatalf("merged stub should call %s for %s, got:\n%s", moduleName, sentinel.goName, generated)
		}
	}
}

func TestSharedStdlibStubCrateUsesMergedConcurrencyForErrorSentinels(t *testing.T) {
	prevDetector := GetConcurrencyDetector()
	SetConcurrencyDetector(NewConcurrencyDetector())
	defer SetConcurrencyDetector(prevDetector)

	concurrentPkg := NewPackageState()
	concurrentPkg.ConcurrentWrappers = true
	rustType := "Arc<" + GetInnerWrapperTypeForConcurrent() + "<Option<Arc<dyn StdError>>>>"
	concurrentPkg.ExternalPackageStubs["errors"] = &externalPackageStub{
		ImportPath: "errors",
		Variables:  map[string]string{"ErrUnsupported": rustType},
		VariableErrors: map[string]externalPackageStubVariableError{
			"ErrUnsupported": {GoName: "ErrUnsupported", PkgPath: "errors", Literal: `"unsupported operation"`},
		},
	}
	nonConcurrentPkg := NewPackageState()
	nonConcurrentPkg.ConcurrentWrappers = false

	dir := t.TempDir()
	if err := WriteSharedStdlibStubCrate(dir, []*PackageState{nonConcurrentPkg, concurrentPkg}, nil); err != nil {
		t.Fatalf("WriteSharedStdlibStubCrate error = %v", err)
	}
	lib, err := os.ReadFile(filepath.Join(dir, "vendor", sharedStdlibStubCrateName, "lib.rs"))
	if err != nil {
		t.Fatalf("ReadFile(lib.rs) error = %v", err)
	}
	code := string(lib)
	if !strings.Contains(code, "std::sync::OnceLock<") || !strings.Contains(code, "Arc<") {
		t.Fatalf("merged concurrent state should emit Arc/OnceLock sentinel support:\n%s", code)
	}
	if strings.Contains(code, "thread_local!") {
		t.Fatalf("merged concurrent state must not emit a thread-local sentinel helper:\n%s", code)
	}
}
