package main

import (
	"go/ast"
	"go/parser"
	"go/token"
	"strings"
	"testing"
)

func TestFormatSliceImportNamesIncludeWrappedFormatter(t *testing.T) {
	ht := &HelperTracker{needsFormatSlice: true}
	names := ht.ImportNames()
	seen := make(map[string]bool)
	for _, name := range names {
		seen[name] = true
	}

	for _, name := range []string{"format_slice", "format_slice_values", "format_slice_wrapped"} {
		if !seen[name] {
			t.Fatalf("ImportNames() missing %q in %v", name, names)
		}
	}
}

// The inline printers of maps of maps call go_display_value for each key, so
// a module other than the crate root that writes one imports it.
func TestInlineMapOfMapsPrinterImportsGoDisplayValue(t *testing.T) {
	helpers := &HelperTracker{}
	SetTranspileContext(&TranspileContext{
		Package: NewPackageState(),
		File:    NewFileState(NewImportTracker(), helpers, nil),
		Helpers: helpers,
	})
	defer SetTranspileContext(nil)

	var out strings.Builder
	writeMapOfMapsDisplay(&out, func() { out.WriteString("m") }, false)
	if !strings.Contains(out.String(), "go_display_value(__k)") {
		t.Fatalf("the printer should format keys with go_display_value: %s", out.String())
	}
	seen := false
	for _, name := range helpers.ImportNames() {
		seen = seen || name == "go_display_value"
	}
	if !seen {
		t.Fatalf("ImportNames() missing go_display_value in %v", helpers.ImportNames())
	}
	if helper := helpers.GenerateHelpers(); !strings.Contains(helper, "fn go_display_value<T: Display>") {
		t.Fatalf("the helpers should define go_display_value:\n%s", helper)
	}
}

func TestGoRWMutexHelperExportsLockMethods(t *testing.T) {
	ht := &HelperTracker{needsGoRWMutex: true}
	helper := ht.GenerateHelperModule()

	for _, want := range []string{"pub struct GoRWMutex", "pub fn r_lock(&self)", "pub fn r_unlock(&self)"} {
		if !strings.Contains(helper, want) {
			t.Fatalf("GoRWMutex helper should export %q for cross-crate ForkLock users:\n%s", want, helper)
		}
	}
}

func TestEmbeddedOwnerRegistryLivesInSharedStdlibHelpers(t *testing.T) {
	ht := &HelperTracker{needsEmbeddedOwnerRegistry: true}

	local := ht.GenerateHelperModuleOmittingSharedStdlibHelpers()
	if strings.Contains(local, "go_embedded_owner_registry") ||
		strings.Contains(local, "go_register_embedded_owner") ||
		strings.Contains(local, "go_lookup_embedded_owner") {
		t.Fatalf("package-local helper module should omit shared embedded-owner registry:\n%s", local)
	}

	shared := ht.GenerateSharedStdlibHelperModule()
	for _, want := range []string{
		"GO_EMBEDDED_OWNER_REGISTRY",
		"pub fn go_register_embedded_owner",
		"pub fn go_lookup_embedded_owner",
	} {
		if !strings.Contains(shared, want) {
			t.Fatalf("shared stdlib helper module missing %q:\n%s", want, shared)
		}
	}

	names := ht.ImportNamesOmittingSharedStdlibHelpers()
	for _, name := range names {
		if name == "go_register_embedded_owner" || name == "go_lookup_embedded_owner" {
			t.Fatalf("package-local helper imports should omit shared embedded-owner registry names: %v", names)
		}
	}

	merged := &HelperTracker{}
	mergeHelperTracker(merged, ht)
	if !strings.Contains(merged.GenerateSharedStdlibHelperModule(), "pub fn go_lookup_embedded_owner") {
		t.Fatalf("merged shared helper state should retain embedded-owner registry need")
	}
}

func TestErrorChainHelperModuleImportsErrorAndPointer(t *testing.T) {
	previous := GetConcurrencyDetector()
	t.Cleanup(func() { SetConcurrencyDetector(previous) })

	for _, concurrent := range []bool{false, true} {
		detector := NewConcurrencyDetector()
		detector.hasChannels = concurrent
		SetConcurrencyDetector(detector)
		helper := (&HelperTracker{needsGoErrorChain: true}).GenerateHelperModule()
		pointerImport := "use std::rc::{Rc};"
		if concurrent {
			pointerImport = "use std::sync::{Arc};"
		}
		for _, want := range []string{"use std::error::Error as StdError;", pointerImport} {
			if !strings.Contains(helper, want) {
				t.Errorf("error-chain helper (concurrent=%v) lacks %q", concurrent, want)
			}
		}
	}
}

func TestGoPtrKeyHelperModuleImportsWrapperTypes(t *testing.T) {
	prevConcurrencyDetector := GetConcurrencyDetector()
	t.Cleanup(func() {
		SetConcurrencyDetector(prevConcurrencyDetector)
	})

	SetConcurrencyDetector(nil)
	helper := (&HelperTracker{needsGoPtrKey: true}).GenerateHelperModule()
	for _, want := range []string{"use std::rc::{Rc};", "use std::cell::{RefCell};"} {
		if !strings.Contains(helper, want) {
			t.Fatalf("single-threaded GoLocalPtrKey helper should import %q:\n%s", want, helper)
		}
	}

	cd := NewConcurrencyDetector()
	cd.hasChannels = true
	SetConcurrencyDetector(cd)
	helper = (&HelperTracker{needsGoPtrKey: true}).GenerateHelperModule()
	// The cells are GoCells, which the helper module defines.
	if !strings.Contains(helper, "use std::sync::{Arc};") || !strings.Contains(helper, "pub struct GoCell<T>") {
		t.Fatalf("concurrent GoLocalPtrKey helper should import Arc and define GoCell:\n%s", helper)
	}
}

func TestGoPtrHelperCloneDoesNotRequireCloneablePointee(t *testing.T) {
	prevConcurrencyDetector := GetConcurrencyDetector()
	t.Cleanup(func() {
		SetConcurrencyDetector(prevConcurrencyDetector)
	})

	SetConcurrencyDetector(nil)
	helper := (&HelperTracker{needsSliceElemPtr: true, needsGoAtomicPointer: true}).GenerateHelperModule()
	for _, forbidden := range []string{
		"pub enum GoPtr<T: Clone + 'static>",
		"impl<T: Clone + 'static> Clone for GoPtr<T>",
		"struct GoAtomicPointer<T: Clone + 'static>",
	} {
		if strings.Contains(helper, forbidden) {
			t.Fatalf("single-threaded GoPtr helper should clone pointer handles without requiring cloned pointees, found %q:\n%s", forbidden, helper)
		}
	}
	for _, want := range []string{
		"pub enum GoPtr<T: 'static>",
		"impl<T: 'static> Clone for GoPtr<T>",
		"impl<T: Clone + 'static> GoPtr<T>",
		"struct GoAtomicPointer<T: 'static>",
		"pub struct GoForeignArrayElemPtrDyn<T: 'static>",
		"Rc<dyn Fn() -> Option<T>>",
		"pub fn array_elem_foreign(",
		"GoPtr::ArrayElem(value) => value.identity_dyn().0.is_null()",
	} {
		if !strings.Contains(helper, want) {
			t.Fatalf("single-threaded GoPtr helper missing %q:\n%s", want, helper)
		}
	}

	cd := NewConcurrencyDetector()
	cd.hasChannels = true
	SetConcurrencyDetector(cd)
	helper = (&HelperTracker{needsSliceElemPtr: true, needsGoAtomicPointer: true}).GenerateHelperModule()
	for _, forbidden := range []string{
		"pub enum GoPtr<T: Clone + Send + Sync + 'static>",
		"impl<T: Clone + Send + Sync + 'static> Clone for GoPtr<T>",
		"struct GoAtomicPointer<T: Clone + Send + Sync + 'static>",
	} {
		if strings.Contains(helper, forbidden) {
			t.Fatalf("concurrent GoPtr helper should clone pointer handles without requiring cloned pointees, found %q:\n%s", forbidden, helper)
		}
	}
	for _, want := range []string{
		"pub enum GoPtr<T: Send + Sync + 'static>",
		"impl<T: Send + Sync + 'static> Clone for GoPtr<T>",
		"impl<T: Clone + Send + Sync + 'static> GoPtr<T>",
		"struct GoAtomicPointer<T: Send + Sync + 'static>",
		"pub struct GoForeignArrayElemPtrDyn<T: Send + Sync + 'static>",
		"Arc<dyn Fn() -> Option<T> + Send + Sync>",
		"pub fn array_elem_foreign(",
		"GoPtr::ArrayElem(value) => value.identity_dyn().0.is_null()",
	} {
		if !strings.Contains(helper, want) {
			t.Fatalf("concurrent GoPtr helper missing %q:\n%s", want, helper)
		}
	}
}

func TestWrapperMutexImportAliasesWhenLocalTypeUsesMutex(t *testing.T) {
	// The std Mutex cells of GO2RUST_GOCELL=0: a GoCell has no name to
	// collide with (TestProgramMutexTypeLeavesGoCellCells).
	t.Setenv("GO2RUST_GOCELL", "0")
	rust := transpileTypedConcurrentRegression(t, `package main

type Mutex struct {
	state int
}

func forceConcurrent() {
	go func() {}()
}
`)

	if !strings.Contains(rust, "use std::sync::{Arc, Mutex as StdMutex};") {
		t.Fatalf("wrapper mutex import should be aliased around local Mutex type:\n%s", rust)
	}
	if !strings.Contains(rust, "pub struct Mutex") {
		t.Fatalf("local Mutex type should keep its Rust type name:\n%s", rust)
	}
	if strings.Contains(rust, "Arc<GoCell<Option<") || strings.Contains(rust, "Arc::new(GoCell::new") {
		t.Fatalf("wrapper output should use the aliased StdMutex name:\n%s", rust)
	}
	if !strings.Contains(rust, "state: Arc<StdMutex<Option<i64>>>") {
		t.Fatalf("struct field wrapper should use StdMutex:\n%s", rust)
	}
	if !strings.Contains(rust, "let __go_default_0_0 = Arc::new(StdMutex::new(Some(0)));") ||
		!strings.Contains(rust, "state: __go_default_0_0") {
		t.Fatalf("struct default wrapper should construct through StdMutex:\n%s", rust)
	}
}

func TestAtomicLoadPointerUsesAliasedWrapperMutexWhenLocalTypeUsesMutex(t *testing.T) {
	// The std Mutex cells of GO2RUST_GOCELL=0: a GoCell has no name to
	// collide with (TestProgramMutexTypeLeavesGoCellCells).
	t.Setenv("GO2RUST_GOCELL", "0")
	rust := transpileTypedConcurrentRegression(t, `package main

import (
	"sync/atomic"
	"unsafe"
)

type Mutex struct{}

type slot struct {
	typ unsafe.Pointer
}

func load(s *slot) unsafe.Pointer {
	return atomic.LoadPointer(&s.typ)
}

func forceConcurrent() {
	go func() {}()
}
`)

	if !strings.Contains(rust, "use std::sync::{Arc, Mutex as StdMutex};") {
		t.Fatalf("wrapper mutex import should be aliased around local Mutex type:\n%s", rust)
	}
	if strings.Contains(rust, "Arc::new(GoCell::new((*__guard).clone()))") {
		t.Fatalf("atomic.LoadPointer should use the aliased StdMutex wrapper constructor:\n%s", rust)
	}
	if !strings.Contains(rust, "Arc::new(StdMutex::new((*__guard).clone()))") {
		t.Fatalf("atomic.LoadPointer should construct the wrapper through StdMutex:\n%s", rust)
	}
}

func TestWrapperMutexImportAliasesWhenSiblingModuleExportsMutex(t *testing.T) {
	// The std Mutex cells of GO2RUST_GOCELL=0: a GoCell has no name to
	// collide with (TestProgramMutexTypeLeavesGoCellCells).
	t.Setenv("GO2RUST_GOCELL", "0")
	fset := token.NewFileSet()
	mutexFile, err := parser.ParseFile(fset, "mutex.go", `package internal_sync

type Mutex struct{}
`, parser.ParseComments)
	if err != nil {
		t.Fatalf("ParseFile(mutex.go) error = %v", err)
	}
	hashFile, err := parser.ParseFile(fset, "hashtriemap.go", `package internal_sync

import "unsafe"

type Holder struct {
	mu Mutex
}

func fromPointer(p unsafe.Pointer) *Holder {
	return (*Holder)(p)
}

func forceConcurrent() {
	go func() {}()
}
`, parser.ParseComments)
	if err != nil {
		t.Fatalf("ParseFile(hashtriemap.go) error = %v", err)
	}
	files := []*ast.File{mutexFile, hashFile}
	typeInfo, err := NewTypeInfo(files, fset)
	if err != nil {
		t.Fatalf("NewTypeInfo error = %v", err)
	}
	cd := NewConcurrencyDetector()
	cd.AnalyzeProject(files)
	prevCD := GetConcurrencyDetector()
	SetConcurrencyDetector(cd)
	defer SetConcurrencyDetector(prevCD)

	packageState := NewPackageState()
	packageState.TypeModuleNames["Mutex"] = "mutex"
	packageState.TypeModuleNames["Holder"] = "hashtriemap"
	SetTranspileContext(&TranspileContext{
		Session:           NewTranspileSession(typeInfo, nil),
		Package:           packageState,
		CurrentModuleName: "hashtriemap",
	})
	defer SetTranspileContext(nil)

	rust, _, _ := Transpile(hashFile, fset, typeInfo)

	if !strings.Contains(rust, "use std::sync::{Arc, Mutex as StdMutex};") {
		t.Fatalf("wrapper mutex import should be aliased around sibling Mutex type:\n%s", rust)
	}
	if strings.Contains(rust, "Arc<GoCell<Option<Mutex>>") || strings.Contains(rust, "Arc::new(GoCell::new") {
		t.Fatalf("wrapper output should use StdMutex when sibling module exports Mutex:\n%s", rust)
	}
	if !strings.Contains(rust, "pub mu: Arc<StdMutex<Option<Mutex>>>") {
		t.Fatalf("same-package Mutex field should keep inner Mutex and use StdMutex wrapper:\n%s", rust)
	}
}

// A program's own Mutex type and the GoCell its variables are held in don't
// collide: the cells name no std Mutex.
func TestProgramMutexTypeLeavesGoCellCells(t *testing.T) {
	rust := transpileTypedConcurrentRegression(t, `package main

type Mutex struct {
	state int
}

func forceConcurrent() {
	go func() {}()
}
`)

	if strings.Contains(rust, "use std::sync::{Arc, Mutex") {
		t.Fatalf("no std Mutex should be imported:\n%s", rust)
	}
	if !strings.Contains(rust, "pub struct Mutex") {
		t.Fatalf("local Mutex type should keep its Rust type name:\n%s", rust)
	}
	if !strings.Contains(rust, "state: Arc<GoCell<Option<i64>>>") {
		t.Fatalf("struct field should be held in a GoCell:\n%s", rust)
	}
}
