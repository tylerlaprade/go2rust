package main

import (
	"fmt"
	"go/ast"
	"go/importer"
	"go/parser"
	"go/token"
	"go/types"
	"golang.org/x/tools/go/packages"
	"os"
	"path/filepath"
	"sort"
	"strings"
)

// PackageLoader loads Go packages with full type information
type PackageLoader struct {
	workDir                    string
	outputDir                  string
	mainPkg                    *packages.Package
	allPackages                map[string]*packages.Package // import path -> package
	packageMapping             map[string]string            // Go import -> Rust crate name
	sourceStdlibPackages       map[string]bool              // stdlib packages selected for source transpilation
	sourceStdlibDepsExpanded   map[string]bool              // selected stdlib packages whose imports were traversed as source deps
	sourceStdlibReachable      map[types.Object]bool        // reachable source-stdlib objects computed for pruning
	crossPackageInterfaceImpls crossPackageInterfaceImplSet // conversions to interfaces of packages the type's package does not import
	packageTypeModules         map[string]map[string]string // import path -> Go type name -> Rust module name
	helperBindingTypeRenames   map[string]map[string]string // import path -> Go type name -> Rust type name (#335)
	// programFormatsWithPlusV says a package of the program formats with
	// %+v, so every package's structs learn the field-name form (#330).
	programFormatsWithPlusV bool
	// programCallsRecover says a package of the program, not of the
	// standard library, calls recover.
	programCallsRecover         bool
	packageStates               map[string]*PackageState
	sliceElemPtrReturnFuncNames map[string]sliceElemPtrReturnInfo
	goPtrParamFuncNames         map[string]map[int]string
	goPtrSlotParamFuncNames     map[string]map[int]string
	goPtrReturnFuncNames        map[string]map[int]goPtrResultInfo
	sliceElemPtrFields          map[string]sliceElemPtrFieldInfo
	goPtrArrayFields            map[string]goPtrArrayFieldInfo
	generatedGoPtrFields        map[string]bool
	comparableByPackage         map[string]map[string]bool
	mapKeyByPackage             map[string]map[string]bool
	pointerComparableByPackage  map[string]map[string]bool
	concurrencyDetector         *ConcurrencyDetector
	fileSet                     *token.FileSet

	// stdlibInspectsProgramAny says a standard-library package translated
	// from source compares or names the program's interface{} values
	// (packageInspectsProgramAnyValues).
	stdlibInspectsProgramAny bool
}

const sharedStdlibStubCrateName = "go2rust_stdlib_stubs"
const sourceStdlibPackagesEnv = "GO2RUST_SOURCE_STDLIB_PACKAGES"

// defaultSourceStdlibPackages are the standard-library packages a program
// gets translated from their Go source without opting in. strconv returns
// *NumError values that errors.As can find and parses and formats numbers
// with Go's own algorithms; math and math/bits are Go's code, loaded with the
// generic path in place of assembly (stdlibNoAsmOverlays); unicode and
// unicode/utf8 carry Go's tables and rules instead of stubs. strings,
// bytes, bufio and io are Go's code too, so a bufio.Scanner reads from a
// strings.Reader through io.Reader as Go's does; internal/bytealg uses the
// generic Go search the other architectures build (stdlibNoAsmOverlays).
// cmp is Go's generic Compare, Less and Or; its stubs had no bodies, so
// cmp.Compare panicked. container/list and container/ring are Go's linked
// lists, whose stubs panicked too. time is Go's code over the clock and
// timers of time_runtime.go, so a Duration is an int64 that prints as
// 1h30m0s and Time formats and adds as in Go; internal/godebug and the
// packages it imports read the GODEBUG settings time consults.
// text/tabwriter is Go's elastic tabstops; its stub's methods panicked.
// sort is Go's pdqsort, Search and Reverse over a sort.Interface; its stub's
// SearchInts and the like panicked, and Reverse and IsSorted had no body.
// container/heap is Go's heap over the program's own sort.Interface; its
// stub's Push, Pop and Fix panicked. math/cmplx is Go's complex functions
// over math; its stub's Abs and Sqrt panicked. context is Go's contexts over
// time's timers and the native sync and sync/atomic: a canceled parent
// cancels its children, and Err gives context.Canceled and
// context.DeadlineExceeded themselves, which errors.Is matches. flag is Go's
// parser of the command line; its stub had no bodies, so flag.Bool
// panicked. math/rand is Go's generators over runtime's random hook, so a
// rand.New(rand.NewSource(42)) gives Go's own sequence; its stub's
// NewSource panicked. encoding/csv is Go's reader and writer of records
// over bufio; its stub's NewReader panicked. hash/fnv is Go's FNV hashes,
// as hash.Hash32 and hash.Hash64 over Go's hash and internal/byteorder;
// its stub's New32a panicked. unicode/utf16 is Go's surrogate pairs; its
// stub's Encode panicked. encoding/hex is Go's encoder, decoder and Dump;
// its stub's Dump panicked. encoding/base64 is Go's encodings over
// encoding/binary's byte orders, whose stub's PutUint32 panicked; binary's
// reflection-driven Read and Write reach reflect's stubs. path is Go's
// slash-separated path functions. hash/crc32 is Go's tables, with the
// generic path in place of the SSE4.2 and CLMUL assembly
// (stdlibNoAsmOverlays), and hash/adler32 is Go's Adler-32; their stubs'
// Checksum and New panicked. crypto/sha256 is Go's SHA-224 and SHA-256 over
// crypto/internal/fips140/sha256, with the generic block function in place
// of the assembly (stdlibNoAsmOverlays); its stub's New panicked.
// crypto/internal/boring is the stand-in of a build without BoringCrypto,
// whose Enabled is false, and crypto/internal/fips140 is the FIPS 140-3
// mode switch, off unless GODEBUG asks for it. math/big is Go's integers,
// rationals and floats, with the Go versions of its arithmetic kernels in
// place of the assembly (stdlibNoAsmOverlays); its stub's Int.Cmp did not
// build. net/url replaces a parser that split the string at "://" and "?"
// and had no other function. log's stub panicked in every function; the
// print calls of log in the main package format their operands where the
// call is (log_format_calls.go). math/rand/v2's stub had no crate; its
// internal/chacha8rand has one hook (chacha8_block_hook.go). crypto/md5,
// crypto/sha1 and crypto/sha512 hash with their generic Go under purego, and
// crypto/internal/fips140only stays a stub: its Enabled is false, as it is
// unless GODEBUG asks for FIPS 140-only mode. crypto/rand reads the
// system's randomness through crypto/internal/sysrand, which is native
// (transpileSysrandRead).
var defaultSourceStdlibPackages = map[string]bool{
	"cmp":                                   true,
	"container/list":                        true,
	"container/ring":                        true,
	"path/filepath":                         true,
	"internal/filepathlite":                 true,
	"internal/stringslite":                  true,
	"internal/bytealg":                      true,
	"math":                                  true,
	"math/bits":                             true,
	"strconv":                               true,
	"unicode":                               true,
	"unicode/utf8":                          true,
	"strings":                               true,
	"bytes":                                 true,
	"bufio":                                 true,
	"io":                                    true,
	"time":                                  true,
	"internal/godebug":                      true,
	"internal/bisect":                       true,
	"internal/godebugs":                     true,
	"text/tabwriter":                        true,
	"container/heap":                        true,
	"sort":                                  true,
	"math/cmplx":                            true,
	"regexp":                                true,
	"regexp/syntax":                         true,
	"context":                               true,
	"flag":                                  true,
	"math/rand":                             true,
	"encoding/csv":                          true,
	"hash":                                  true,
	"hash/fnv":                              true,
	"hash/crc32":                            true,
	"hash/adler32":                          true,
	"internal/byteorder":                    true,
	"unicode/utf16":                         true,
	"encoding/hex":                          true,
	"encoding/base64":                       true,
	"encoding/binary":                       true,
	"path":                                  true,
	"crypto":                                true,
	"crypto/sha256":                         true,
	"crypto/internal/boring":                true,
	"crypto/internal/fips140":               true,
	"crypto/internal/fips140/sha256":        true,
	"crypto/internal/fips140deps/byteorder": true,
	"crypto/internal/fips140deps/godebug":   true,
	"math/big":                              true,
	"net/url":                               true,
	"log":                                   true,
	"log/internal":                          true,
	"math/rand/v2":                          true,
	"internal/chacha8rand":                  true,
	"crypto/md5":                            true,
	"crypto/sha1":                           true,
	"crypto/sha512":                         true,
	"crypto/internal/fips140/sha512":        true,
	"crypto/subtle":                         true,
	"crypto/internal/fips140/subtle":        true,
	"crypto/internal/fips140/alias":         true,
	"crypto/internal/impl":                  true,
	"crypto/internal/boring/sig":            true,
	"crypto/rand":                           true,
	"crypto/internal/randutil":              true,
	"compress/flate":                        true,
	"compress/gzip":                         true,
	"compress/zlib":                         true,
	"encoding/base32":                       true,
	"encoding/pem":                          true,
	"html":                                  true,
	"image/color":                           true,
	"text/scanner":                          true,
	"encoding/ascii85":                      true,
}

// SetOutputDir writes the vendor crates under dir instead of the directory
// the packages load from.
func (pl *PackageLoader) SetOutputDir(dir string) {
	pl.outputDir = dir
}

// NewPackageLoader creates a new package loader
func NewPackageLoader(workDir string) *PackageLoader {
	return &PackageLoader{
		workDir:                     workDir,
		outputDir:                   workDir,
		allPackages:                 make(map[string]*packages.Package),
		packageMapping:              make(map[string]string),
		sourceStdlibPackages:        make(map[string]bool),
		sourceStdlibDepsExpanded:    make(map[string]bool),
		packageTypeModules:          make(map[string]map[string]string),
		helperBindingTypeRenames:    make(map[string]map[string]string),
		packageStates:               make(map[string]*PackageState),
		sliceElemPtrReturnFuncNames: make(map[string]sliceElemPtrReturnInfo),
		goPtrParamFuncNames:         make(map[string]map[int]string),
		goPtrSlotParamFuncNames:     make(map[string]map[int]string),
		goPtrReturnFuncNames:        make(map[string]map[int]goPtrResultInfo),
		sliceElemPtrFields:          make(map[string]sliceElemPtrFieldInfo),
		goPtrArrayFields:            make(map[string]goPtrArrayFieldInfo),
		generatedGoPtrFields:        make(map[string]bool),
		comparableByPackage:         make(map[string]map[string]bool),
		mapKeyByPackage:             make(map[string]map[string]bool),
		pointerComparableByPackage:  make(map[string]map[string]bool),
	}
}

// LoadWithDependencies loads the main package and all its dependencies with full type info
func (pl *PackageLoader) LoadWithDependencies(patterns []string) error {
	// Configure package loading to get everything we need
	cfg := &packages.Config{
		Mode: packages.NeedName |
			packages.NeedFiles |
			packages.NeedCompiledGoFiles |
			packages.NeedImports |
			packages.NeedDeps |
			packages.NeedTypes |
			packages.NeedSyntax |
			packages.NeedTypesInfo,
		Dir:        pl.workDir,
		Tests:      false,
		BuildFlags: packageLoadBuildFlags(os.Getenv("GOFLAGS")),
		Overlay:    stdlibNoAsmOverlay(),
	}

	// Load the packages
	pkgs, err := packages.Load(cfg, patterns...)
	if err != nil {
		return fmt.Errorf("failed to load packages: %v", err)
	}
	// A standard-library package translated from source that calls slices
	// or maps gets its copies of them in its source, and the program is
	// loaded again so that every package sees that source (DEV-223).
	if len(pkgs) > 0 {
		if rewritten := stdlibPackagesWithGenericCopies(pkgs[0]); len(rewritten) > 0 {
			reloadCfg := *cfg
			reloadCfg.Overlay = map[string][]byte{}
			for path, content := range cfg.Overlay {
				reloadCfg.Overlay[path] = content
			}
			for path, content := range rewritten {
				reloadCfg.Overlay[path] = content
			}
			if reloaded, err := packages.Load(&reloadCfg, patterns...); err == nil && len(reloaded) > 0 && !packagesHaveErrors(reloaded[0], rewritten) {
				pkgs = reloaded
			} else {
				stdlibInlineDebugf("the program does not load with the copies: %v", err)
			}
		}
	}

	// Check for errors but continue
	for _, pkg := range pkgs {
		if len(pkg.Errors) > 0 {
			for _, err := range pkg.Errors {
				fmt.Fprintf(os.Stderr, "Package loading warning: %v\n", err)
			}
		}
	}

	if len(pkgs) == 0 {
		return fmt.Errorf("no packages found")
	}

	// Log what we found
	for _, pkg := range pkgs {
		fmt.Fprintf(os.Stderr, "Loaded package: %s\n", pkg.PkgPath)
	}

	// Store the main package
	pl.mainPkg = pkgs[0]
	pl.fileSet = pl.mainPkg.Fset

	fmt.Fprintf(os.Stderr, "Main package has %d imports\n", len(pl.mainPkg.Imports))
	for path, pkg := range pl.mainPkg.Imports {
		fmt.Fprintf(os.Stderr, "  Import: %s -> %s\n", path, pkg.PkgPath)
	}

	// Collect all packages (including transitive dependencies)
	pl.collectAllPackages(pl.mainPkg)
	if err := pl.loadLocalModuleFallbacks(); err != nil {
		fmt.Fprintf(os.Stderr, "Package loading warning: %v\n", err)
	}

	pl.collectFileModeSourcePackage()
	pl.collectIterPullSourcePackages()

	fmt.Fprintf(os.Stderr, "Loaded %d packages with full type information\n", len(pl.allPackages))
	for _, pkg := range pl.allPackages {
		// A program may name a variable nil, shadowing the predeclared nil.
		if pkg != nil {
			renameShadowingNilBindings(pkg.TypesInfo, pkg.Syntax)
			renameLocalConstantsBoundAgain(pkg.TypesInfo, pkg.Syntax)
			normalizeProgramSyntax(pkg.TypesInfo, pkg.Syntax)
			unparenTypeDeclarations(pkg.Syntax)
		}
	}
	pl.rewriteMainMethodExpressionCalls()
	pl.nameMainAnonymousInterfaces()
	pl.monomorphizeMainPackage()
	// The packages the stdlib generic copies import are collected there,
	// after the loop above.
	for _, pkg := range pl.allPackages {
		if pkg != nil {
			unparenTypeDeclarations(pkg.Syntax)
		}
	}
	pl.rewriteMainLogFormatCalls()
	pl.rewriteMainGenericUnderlyingCalls()
	pl.rewriteMainGoSyntaxVerbs()
	pl.rewriteMainPointerSlots()
	pl.boxCapturedReboundVariables()
	return nil
}

// FileMode is declared by io/fs and re-exported by os. Pure FileMode
// operations can use its Go methods without importing an os filesystem handle.
// Mixing those handles with source io/fs still introduces a Cargo cycle.
func fileModeSourceCompatible(obj types.Object) bool {
	if obj == nil || obj.Pkg() == nil || (obj.Pkg().Path() != "os" && obj.Pkg().Path() != "io/fs") {
		return true
	}
	switch o := obj.(type) {
	case *types.Func:
		if isFSFileMode(receiverNamed(o)) {
			return true
		}
		// Simple native calls such as os.Getenv do not carry filesystem
		// handles, interfaces or error types across the crate boundary.
		sig := o.Type().(*types.Signature)
		if o.Pkg().Path() != "os" || sig.Recv() != nil {
			return false
		}
		for _, tuple := range []*types.Tuple{sig.Params(), sig.Results()} {
			for i := 0; i < tuple.Len(); i++ {
				if _, ok := types.Unalias(tuple.At(i).Type()).(*types.Basic); !ok {
					return false
				}
			}
		}
	case *types.TypeName:
		named, _ := types.Unalias(o.Type()).(*types.Named)
		return isFSFileMode(named)
	case *types.Var:
		return false
	}
	return true
}

// A FileMode value can call its source methods implicitly. In particular,
// fmt prints it through String even if the program never selects the method.
func sourceFileModeUses(info *types.Info) (usesMode, compatible bool) {
	if info == nil {
		return false, false
	}
	for _, obj := range info.Uses {
		if !fileModeSourceCompatible(obj) {
			return false, false
		}
		if fn, ok := obj.(*types.Func); ok && isFSFileMode(receiverNamed(fn)) {
			usesMode = true
		}
		if named, ok := types.Unalias(obj.Type()).(*types.Named); ok && isFSFileMode(named) {
			usesMode = true
		}
	}
	return usesMode, true
}

func isFSFileMode(named *types.Named) bool {
	return named != nil && named.Obj().Pkg() != nil && named.Obj().Pkg().Path() == "io/fs" && named.Obj().Name() == "FileMode"
}

// collectIterPullSourcePackages translates iter from source, with the
// internal/race it imports, for a program that calls iter.Pull or Pull2:
// Go's Pull runs the sequence as a coroutine over runtime hooks
// (coro_runtime.go), where the stub's Pull did not build. Another program
// keeps iter's stub, whose Seq types are all strings and the other
// packages use, so that iter's crate, and the comparisons of interface
// values in Pull, don't reach it.
func (pl *PackageLoader) collectIterPullSourcePackages() {
	if pl.mainPkg == nil || pl.sourceStdlibPackages["iter"] {
		return
	}
	needed := false
	for path, pkg := range pl.allPackages {
		if pkg == nil || pkg.TypesInfo == nil || (pkg != pl.mainPkg && isStdlibPackage(path)) {
			continue
		}
		for _, obj := range pkg.TypesInfo.Uses {
			if fn, ok := obj.(*types.Func); ok && fn.Pkg() != nil && fn.Pkg().Path() == "iter" && (fn.Name() == "Pull" || fn.Name() == "Pull2") {
				needed = true
				break
			}
		}
	}
	if !needed {
		return
	}
	loaded := loadedPackagesByPath(pl.mainPkg)
	iterPkg := loaded["iter"]
	if iterPkg == nil {
		return
	}
	pl.sourceStdlibPackages["iter"] = true
	if loaded["internal/race"] != nil {
		pl.sourceStdlibPackages["internal/race"] = true
	}
	pl.collectAllPackagesFrom(iterPkg, false)
}

func (pl *PackageLoader) collectFileModeSourcePackage() {
	needed := false
	for path, pkg := range pl.allPackages {
		if pkg != pl.mainPkg && isStdlibPackage(path) {
			continue
		}
		usesMode, compatible := sourceFileModeUses(pkg.TypesInfo)
		if !compatible {
			return
		}
		needed = needed || usesMode
	}
	if needed && !pl.isSourceStdlibPackage("io/fs") {
		for obj := range pl.computeSourceStdlibReachable() {
			if !fileModeSourceCompatible(obj) {
				return
			}
		}
		if fs := loadedPackagesByPath(pl.mainPkg)["io/fs"]; fs != nil {
			pl.sourceStdlibPackages[fs.PkgPath] = true
			pl.collectAllPackagesFrom(fs, false)
		}
	}
}

// rewriteMainLogFormatCalls formats the operands of each print call of log
// in the main package where the call is; see log_format_calls.go.
func (pl *PackageLoader) rewriteMainLogFormatCalls() {
	pkg := pl.mainPkg
	if pkg == nil || pkg.Types == nil || pkg.TypesInfo == nil || len(pkg.Syntax) == 0 || !pl.isSourceStdlibPackage("log") {
		return
	}
	fileSet := pkg.Fset
	if fileSet == nil {
		fileSet = pl.fileSet
	}
	files, ti, ok := rewriteLogFormatCalls(pkg.PkgPath, pkg.Syntax, fileSet, pkg.TypesInfo, pl.projectImporter())
	if !ok {
		return
	}
	pkg.Syntax = files
	pkg.Types = ti.pkg
	pkg.TypesInfo = ti.info
}

// rewriteMainGenericUnderlyingCalls calls the instance of the underlying
// type of a generic library function that stays a Rust generic, for a
// defined integer type argument; see generic_underlying_calls.go.
func (pl *PackageLoader) rewriteMainGenericUnderlyingCalls() {
	pkg := pl.mainPkg
	if pkg == nil || pkg.Types == nil || pkg.TypesInfo == nil || len(pkg.Syntax) == 0 {
		return
	}
	fileSet := pkg.Fset
	if fileSet == nil {
		fileSet = pl.fileSet
	}
	files, ti, ok := rewriteGenericUnderlyingCalls(pkg.PkgPath, pkg.Syntax, fileSet, pkg.TypesInfo, pkg.Types, loadedPackagesByPath(pkg), pl.isSourceStdlibPackage, pl.projectImporter())
	if !ok {
		return
	}
	pkg.Syntax = files
	pkg.Types = ti.pkg
	pkg.TypesInfo = ti.info
}

// rewriteMainGoSyntaxVerbs writes each %#v of the main package with a
// helper written in Go; see gosyntax_verb.go.
func (pl *PackageLoader) rewriteMainGoSyntaxVerbs() {
	pkg := pl.mainPkg
	if pkg == nil || pkg.Types == nil || pkg.TypesInfo == nil || len(pkg.Syntax) == 0 {
		return
	}
	fileSet := pkg.Fset
	if fileSet == nil {
		fileSet = pl.fileSet
	}
	files, ti, ok := rewriteGoSyntaxVerbs(pkg.PkgPath, pkg.Syntax, fileSet, pkg.TypesInfo, pkg.Types, pl.projectImporter())
	if !ok {
		return
	}
	pkg.Syntax = files
	pkg.Types = ti.pkg
	pkg.TypesInfo = ti.info
}

// rewriteMainPointerSlots makes each **T of the main package a slot that
// rebinds the pointer it points at; see pointer_slot.go.
func (pl *PackageLoader) rewriteMainPointerSlots() {
	pkg := pl.mainPkg
	if pkg == nil || pkg.Types == nil || pkg.TypesInfo == nil || len(pkg.Syntax) == 0 {
		return
	}
	fileSet := pkg.Fset
	if fileSet == nil {
		fileSet = pl.fileSet
	}
	imp := pl.projectImporter()
	files, ok := rewritePointerSlots(pkg.PkgPath, pkg.Syntax, fileSet, pkg.TypesInfo, imp)
	if !ok {
		return
	}
	ti, err := NewTypeInfoWithImporter(pkg.PkgPath, files, fileSet, imp)
	if err != nil || ti == nil {
		pointerSlotDebugf("%s: the rewrite does not type-check: %v", pkg.PkgPath, err)
		return
	}
	pkg.Syntax = files
	pkg.Types = ti.pkg
	pkg.TypesInfo = ti.info
}

// boxCapturedReboundVariables gives a cell to each pointer, map or channel
// variable of the program's own packages that a closure captures and that is
// assigned after the closure is made; see closure_box.go.
func (pl *PackageLoader) boxCapturedReboundVariables() {
	paths := make([]string, 0, len(pl.allPackages))
	for path := range pl.allPackages {
		paths = append(paths, path)
	}
	sort.Strings(paths)
	for _, path := range paths {
		pkg := pl.allPackages[path]
		if pkg == nil || pkg.TypesInfo == nil || pkg.Types == nil || isStdlibPackage(pkg.PkgPath) {
			continue
		}
		fileSet := pkg.Fset
		if fileSet == nil {
			fileSet = pl.fileSet
		}
		boxCapturedReboundVariables(&TypeInfo{info: pkg.TypesInfo, pkg: pkg.Types}, fileSet, pkg.Syntax)
	}
}

// monomorphizeMainPackage writes the main package's generic declarations
// once per instantiation, as the project generator does for a program with
// no dependencies.
func (pl *PackageLoader) monomorphizeMainPackage() {
	pkg := pl.mainPkg
	if pkg == nil || pkg.Types == nil || len(pkg.Syntax) == 0 {
		return
	}
	fileSet := pkg.Fset
	if fileSet == nil {
		fileSet = pl.fileSet
	}
	imp := pl.projectImporter()
	if pl.monomorphizeWithStdlibGenerics(pkg, fileSet, imp) {
		return
	}
	files, ok := monomorphizeGenericsWith(pkg.PkgPath, pkg.Syntax, fileSet, imp)
	if !ok {
		return
	}
	ti, err := NewTypeInfoWithImporter(pkg.PkgPath, files, fileSet, imp)
	if err != nil || ti == nil {
		return
	}
	pkg.Syntax = files
	pkg.Types = ti.pkg
	pkg.TypesInfo = ti.info
}

// monomorphizeWithStdlibGenerics copies the generic functions of slices,
// maps and cmp that pkg calls into it (stdlib_generic_inline.go) and
// monomorphizes the result, and reports whether it did. The packages the
// copies import are collected as pkg's imports are.
func (pl *PackageLoader) monomorphizeWithStdlibGenerics(pkg *packages.Package, fileSet *token.FileSet, imp *projectImporter) bool {
	// The copies of the program's other packages' generics are made with
	// those of slices, maps and cmp; when they do not apply, the latter are
	// made alone.
	for _, stdlibOnly := range []bool{false, true} {
		if pl.monomorphizeWithGenericCopies(pkg, fileSet, imp, stdlibOnly) {
			return true
		}
	}
	return false
}

func (pl *PackageLoader) monomorphizeWithGenericCopies(pkg *packages.Package, fileSet *token.FileSet, imp *projectImporter, stdlibOnly bool) bool {
	inlined, deps, ok := inlineGenericCopies(pkg, fileSet, imp, stdlibOnly)
	if !ok {
		return false
	}
	checkImp := stdlibInlineImporter{base: imp, deps: deps}
	files, ok := monomorphizeGenericsWith(pkg.PkgPath, inlined, fileSet, checkImp)
	if !ok {
		stdlibInlineDebugf("%s: the copies do not monomorphize", pkg.PkgPath)
		return false
	}
	ti, err := NewTypeInfoWithImporter(pkg.PkgPath, files, fileSet, checkImp)
	if err != nil || ti == nil {
		stdlibInlineDebugf("%s: the monomorphized copies do not type-check: %v", pkg.PkgPath, err)
		return false
	}
	pkg.Syntax = files
	pkg.Types = ti.pkg
	pkg.TypesInfo = ti.info
	paths := make([]string, 0, len(deps))
	for path := range deps {
		paths = append(paths, path)
	}
	sort.Strings(paths)
	for _, path := range paths {
		if _, ok := pkg.Imports[path]; ok || !filesImportPath(files, path) {
			continue
		}
		if pkg.Imports == nil {
			pkg.Imports = map[string]*packages.Package{}
		}
		pkg.Imports[path] = deps[path]
		pl.collectAllPackagesFrom(deps[path], false)
	}
	return true
}

func packageLoadBuildFlags(goFlags string) []string {
	if goFlagsHasTags(goFlags) {
		return nil
	}
	return []string{"-tags=purego"}
}

func goFlagsHasTags(goFlags string) bool {
	for _, flag := range strings.Fields(goFlags) {
		if flag == "-tags" || strings.HasPrefix(flag, "-tags=") {
			return true
		}
	}
	return false
}

// collectAllPackages recursively collects all packages
func (pl *PackageLoader) collectAllPackages(pkg *packages.Package) {
	pl.collectAllPackagesFrom(pkg, false)
}

func (pl *PackageLoader) collectAllPackagesFrom(pkg *packages.Package, forceSourceStdlib bool) {
	if pkg == nil {
		return
	}

	// Handle main package specially
	if pkg.PkgPath == "" || pkg.PkgPath == "simpletest" || pkg.PkgPath == "testpkg" {
		pkg.PkgPath = "main"
	}

	if pl.sourceStdlibPackages == nil {
		pl.sourceStdlibPackages = make(map[string]bool)
	}
	if pl.sourceStdlibDepsExpanded == nil {
		pl.sourceStdlibDepsExpanded = make(map[string]bool)
	}

	isMain := pkg == pl.mainPkg || pkg.PkgPath == "main"
	isStdlib := isStdlibPackage(pkg.PkgPath)
	isSourceableStdlib := isStdlib && isSourceTranspilableStdlibPackage(pkg.PkgPath)
	isSourceStdlib := isSourceableStdlib && (forceSourceStdlib || pl.sourceStdlibPackages[pkg.PkgPath] || shouldTranspileStdlibPackage(pkg.PkgPath))
	expandSourceDeps := isSourceStdlib && (forceSourceStdlib || pl.sourceStdlibDepsExpanded[pkg.PkgPath] || sourceStdlibPackagePatternExpandsDeps(pkg.PkgPath, os.Getenv(sourceStdlibPackagesEnv)))

	// Skip if already processed, but still expand its stdlib dependency closure
	// if a later +deps edge reaches a package that was first collected directly.
	if _, exists := pl.allPackages[pkg.PkgPath]; exists {
		if expandSourceDeps && !pl.sourceStdlibDepsExpanded[pkg.PkgPath] {
			pl.sourceStdlibDepsExpanded[pkg.PkgPath] = true
			for importPath, imp := range pkg.Imports {
				if imp != nil && imp.PkgPath == "" && importPath != "" {
					imp.PkgPath = importPath
				}
				pl.collectAllPackagesFrom(imp, isStdlibPackage(importPath) && isSourceTranspilableStdlibPackage(importPath))
			}
		}
		return
	}

	if !isMain && isStdlib && !isSourceStdlib {
		return
	}
	if isSourceStdlib {
		pl.sourceStdlibPackages[pkg.PkgPath] = true
	}
	if expandSourceDeps {
		pl.sourceStdlibDepsExpanded[pkg.PkgPath] = true
	}

	// Store the package
	pl.allPackages[pkg.PkgPath] = pkg

	// Generate Rust crate name for external packages
	if !isMain {
		crateName := pl.goPathToRustCrate(pkg.PkgPath)
		pl.packageMapping[pkg.PkgPath] = crateName
		fmt.Fprintf(os.Stderr, "Found package: %s -> %s\n", pkg.PkgPath, crateName)
	}

	// Recursively process imports
	for importPath, imp := range pkg.Imports {
		if imp != nil && imp.PkgPath == "" && importPath != "" {
			imp.PkgPath = importPath
		}
		pl.collectAllPackagesFrom(imp, expandSourceDeps && isStdlibPackage(importPath) && isSourceTranspilableStdlibPackage(importPath))
	}
}

func (pl *PackageLoader) loadLocalModuleFallbacks() error {
	if pl.mainPkg == nil {
		return nil
	}
	modulePath, err := pl.readModulePath()
	if err == nil && modulePath != "" {
		if err := pl.loadLocalImportsForPackage(pl.mainPkg, modulePath, make(map[string]bool)); err != nil {
			return err
		}
	}
	inferredModulePath := pl.inferModulePathFromLocalImports()
	if inferredModulePath != "" && inferredModulePath != modulePath {
		if err := pl.loadLocalImportsForPackage(pl.mainPkg, inferredModulePath, make(map[string]bool)); err != nil {
			return err
		}
	}
	// Type-check every parsed-but-not-yet-checked local-module fallback using
	// the project importer so siblings can resolve each other. Without this
	// pass, any local module that no other local module imports would keep
	// pkg.TypesInfo == nil, and the transpiler would later hit nil-typeInfo
	// branches — which AGENTS.md classifies as a loader bug.
	imp := pl.projectImporter()
	keys := make([]string, 0, len(pl.allPackages))
	for path := range pl.allPackages {
		keys = append(keys, path)
	}
	sort.Strings(keys)
	for _, path := range keys {
		pkg := pl.allPackages[path]
		if pkg == nil || pkg.Types != nil || len(pkg.Syntax) == 0 {
			continue
		}
		if err := pl.typeCheckLocalPackage(pkg, imp); err != nil {
			fmt.Fprintf(os.Stderr, "Package loading warning: type-check for %s failed: %v\n", path, err)
		}
	}
	return nil
}

func (pl *PackageLoader) readModulePath() (string, error) {
	data, err := os.ReadFile(filepath.Join(pl.workDir, "go.mod"))
	if err != nil {
		return "", err
	}
	for _, line := range strings.Split(string(data), "\n") {
		fields := strings.Fields(line)
		if len(fields) >= 2 && fields[0] == "module" {
			return fields[1], nil
		}
	}
	return "", nil
}

func (pl *PackageLoader) loadLocalImportsForPackage(pkg *packages.Package, modulePath string, visited map[string]bool) error {
	if pkg == nil {
		return nil
	}
	importPaths := make(map[string]bool)
	for _, file := range pkg.Syntax {
		for _, imp := range file.Imports {
			if imp == nil || imp.Path == nil {
				continue
			}
			importPath := strings.Trim(imp.Path.Value, `"`)
			importPaths[importPath] = true
		}
	}
	for importPath := range pkg.Imports {
		importPaths[importPath] = true
	}
	paths := make([]string, 0, len(importPaths))
	for importPath := range importPaths {
		paths = append(paths, importPath)
	}
	sort.Strings(paths)
	for _, importPath := range paths {
		if !localModuleImportPath(importPath, modulePath) {
			continue
		}
		if pkg.Imports == nil {
			pkg.Imports = make(map[string]*packages.Package)
		}
		if existing := pkg.Imports[importPath]; existing != nil && existing.PkgPath != "" && len(existing.Syntax) > 0 {
			continue
		}
		localPkg, err := pl.loadLocalModulePackage(importPath, modulePath)
		if err != nil {
			fmt.Fprintf(os.Stderr, "Package loading warning: local fallback for %s failed: %v\n", importPath, err)
			continue
		}
		pkg.Imports[importPath] = localPkg
		pl.allPackages[importPath] = localPkg
		if _, exists := pl.packageMapping[importPath]; !exists {
			crateName := pl.goPathToRustCrate(importPath)
			pl.packageMapping[importPath] = crateName
			fmt.Fprintf(os.Stderr, "Found package: %s -> %s\n", importPath, crateName)
		}
		if !visited[importPath] {
			visited[importPath] = true
			if err := pl.loadLocalImportsForPackage(localPkg, modulePath, visited); err != nil {
				return err
			}
		}
	}
	return nil
}

func localModuleImportPath(importPath, modulePath string) bool {
	return importPath == modulePath || strings.HasPrefix(importPath, modulePath+"/")
}

func (pl *PackageLoader) inferModulePathFromLocalImports() string {
	if pl.mainPkg == nil {
		return ""
	}
	importPaths := make(map[string]bool)
	for _, file := range pl.mainPkg.Syntax {
		for _, imp := range file.Imports {
			if imp == nil || imp.Path == nil {
				continue
			}
			importPath := strings.Trim(imp.Path.Value, `"`)
			importPaths[importPath] = true
		}
	}
	for importPath := range pl.mainPkg.Imports {
		importPaths[importPath] = true
	}
	paths := make([]string, 0, len(importPaths))
	for importPath := range importPaths {
		paths = append(paths, importPath)
	}
	sort.Strings(paths)
	for _, importPath := range paths {
		if isStdlibPackage(importPath) {
			continue
		}
		parts := strings.Split(importPath, "/")
		for i := 1; i < len(parts); i++ {
			rel := strings.Join(parts[i:], "/")
			if directoryHasGoFiles(filepath.Join(pl.workDir, rel)) {
				return strings.Join(parts[:i], "/")
			}
		}
	}
	return ""
}

func directoryHasGoFiles(dir string) bool {
	entries, err := os.ReadDir(dir)
	if err != nil {
		return false
	}
	for _, entry := range entries {
		if !entry.IsDir() && strings.HasSuffix(entry.Name(), ".go") {
			return true
		}
	}
	return false
}

func shouldTranspileStdlibPackage(importPath string) bool {
	if !isStdlibPackage(importPath) {
		return false
	}
	if !isSourceTranspilableStdlibPackage(importPath) {
		return false
	}
	if defaultSourceStdlibPackages[importPath] {
		return true
	}
	return sourceStdlibPackagePatternMatches(importPath, os.Getenv(sourceStdlibPackagesEnv))
}

func isSourceTranspilableStdlibPackage(importPath string) bool {
	// unsafe is a compiler-provided language package. Its public surface is
	// declarations for intrinsic operations, not ordinary Go source bodies, and
	// codegen already lowers it through the unsafe intrinsic path.
	//
	// runtime is also compiler/runtime implementation infrastructure, not an
	// ordinary source dependency. Source-stdlib +deps expansion can reach it
	// through os, but transpiling runtime pulls in compiler intrinsics and
	// assembly-backed declarations instead of moving user-visible stdlib
	// packages toward bridge retirement.
	//
	// These two are the narrowest case of the stdlib boundary. The full
	// native tier is defined by stdlibBoundaryTier in stdlib_boundary.go; see
	// docs/stdlib_boundary.md. This function does not consult it yet, so the
	// loader still source-transpiles other native-tier packages when a
	// fixture opts in. TestStdlibBoundaryFixtureRatchet holds that set fixed
	// until the loader enforces the boundary.
	return importPath != "unsafe" && importPath != "runtime"
}

func (pl *PackageLoader) isSourceStdlibPackage(importPath string) bool {
	if !isStdlibPackage(importPath) {
		return false
	}
	if !isSourceTranspilableStdlibPackage(importPath) {
		return false
	}
	if pl != nil && pl.sourceStdlibPackages[importPath] {
		return true
	}
	return shouldTranspileStdlibPackage(importPath)
}

func sourceStdlibPackagePatternMatches(importPath, patterns string) bool {
	return sourceStdlibPackagePatternMatchesWithMode(importPath, patterns, false)
}

func sourceStdlibPackagePatternExpandsDeps(importPath, patterns string) bool {
	return sourceStdlibPackagePatternMatchesWithMode(importPath, patterns, true)
}

func sourceStdlibPackagePatternMatchesWithMode(importPath, patterns string, requireDeps bool) bool {
	for _, pattern := range strings.FieldsFunc(patterns, func(r rune) bool {
		return r == ',' || r == ';' || r == ':' || r == ' ' || r == '\t' || r == '\n'
	}) {
		pattern = strings.TrimSpace(pattern)
		if pattern == "" {
			continue
		}
		deps := false
		if strings.HasSuffix(pattern, "+deps") {
			pattern = strings.TrimSuffix(pattern, "+deps")
			deps = true
		}
		if pattern == "" {
			continue
		}
		if requireDeps && !deps {
			continue
		}
		if pattern == "all" || pattern == "std" {
			return true
		}
		if strings.HasSuffix(pattern, "/...") {
			prefix := strings.TrimSuffix(pattern, "/...")
			if importPath == prefix || strings.HasPrefix(importPath, prefix+"/") {
				return true
			}
			continue
		}
		if importPath == pattern {
			return true
		}
	}
	return false
}

// projectImporter resolves Go import paths first against the packages already
// loaded into pl.allPackages (including transpiler-managed local module
// fallbacks) and falls back to importer.Default() for stdlib paths. This is
// what makes local modules type-check fully: without it, types.Config.Check
// silently leaves info.Types / info.Uses with holes for every cross-package
// reference, and the transpiler then visits AST nodes whose go/types data is
// nil — which is the bug class AGENTS.md explicitly forbids working around
// with syntax heuristics.
type projectImporter struct {
	pl       *PackageLoader
	fallback types.Importer
}

func (pi *projectImporter) Import(path string) (*types.Package, error) {
	if pi.pl != nil {
		if pkg, ok := pi.pl.allPackages[path]; ok && pkg != nil && pkg.Types != nil {
			return pkg.Types, nil
		}
		// Trigger lazy type-checking of pending local modules. Parse-only
		// fallback packages have Syntax populated but Types nil; resolve them
		// on demand so siblings can see each other.
		if pkg, ok := pi.pl.allPackages[path]; ok && pkg != nil && pkg.Types == nil && len(pkg.Syntax) > 0 {
			if err := pi.pl.typeCheckLocalPackage(pkg, pi); err != nil {
				return nil, err
			}
			if pkg.Types != nil {
				return pkg.Types, nil
			}
		}
	}
	if pi.fallback == nil {
		return nil, fmt.Errorf("package %q not found", path)
	}
	return pi.fallback.Import(path)
}

func (pl *PackageLoader) projectImporter() *projectImporter {
	return &projectImporter{pl: pl, fallback: importer.Default()}
}

// loadLocalModulePackage parses the Go files of a local module without
// type-checking. Type-checking is deferred to typeCheckLocalPackage so the
// shared projectImporter can resolve sibling local modules. Caller must call
// typeCheckLocalPackage (directly or via lazy projectImporter.Import) before
// the resulting *packages.Package is used for transpilation.
func (pl *PackageLoader) loadLocalModulePackage(importPath, modulePath string) (*packages.Package, error) {
	rel := strings.TrimPrefix(importPath, modulePath)
	rel = strings.TrimPrefix(rel, "/")
	dir := pl.workDir
	if rel != "" {
		dir = filepath.Join(pl.workDir, rel)
	}
	entries, err := os.ReadDir(dir)
	if err != nil {
		return nil, err
	}
	fileSet := pl.fileSet
	if fileSet == nil {
		fileSet = token.NewFileSet()
		pl.fileSet = fileSet
	}
	var files []*ast.File
	var filenames []string
	for _, entry := range entries {
		if entry.IsDir() {
			continue
		}
		name := entry.Name()
		if !strings.HasSuffix(name, ".go") || strings.HasSuffix(name, "_test.go") {
			continue
		}
		filename := filepath.Join(dir, name)
		file, err := parser.ParseFile(fileSet, filename, nil, parser.ParseComments|parser.SkipObjectResolution)
		if err != nil {
			return nil, err
		}
		files = append(files, file)
		filenames = append(filenames, filename)
	}
	if len(files) == 0 {
		return nil, fmt.Errorf("no Go files found in %s", dir)
	}
	pkgName := files[0].Name.Name
	return &packages.Package{
		Name:            pkgName,
		PkgPath:         importPath,
		Fset:            fileSet,
		GoFiles:         filenames,
		CompiledGoFiles: filenames,
		Syntax:          files,
		Imports:         make(map[string]*packages.Package),
	}, nil
}

// typeCheckLocalPackage runs go/types over a previously parsed local-module
// package. The supplied importer must resolve any sibling local modules
// (typically the shared projectImporter). On success the package's Types and
// TypesInfo fields are populated and the result is registered as a TypeInfo
// for downstream lookups; on failure the caller will see incomplete type info
// and the transpiler will hit nil-typeInfo branches — which AGENTS.md says
// must be treated as a loader bug, not patched over.
func (pl *PackageLoader) typeCheckLocalPackage(pkg *packages.Package, imp types.Importer) error {
	if pkg == nil {
		return fmt.Errorf("typeCheckLocalPackage: nil package")
	}
	if pkg.Types != nil {
		return nil // already type-checked
	}
	if len(pkg.Syntax) == 0 {
		return fmt.Errorf("typeCheckLocalPackage: no syntax for %s", pkg.PkgPath)
	}
	fileSet := pkg.Fset
	if fileSet == nil {
		fileSet = pl.fileSet
	}
	if imp == nil {
		imp = pl.projectImporter()
	}
	ti, err := NewTypeInfoWithImporter(pkg.PkgPath, pkg.Syntax, fileSet, imp)
	if err != nil {
		return fmt.Errorf("type-check %s: %w", pkg.PkgPath, err)
	}
	pkg.Types = ti.pkg
	pkg.TypesInfo = ti.info
	return nil
}

// TranspileAll transpiles all loaded packages
func (pl *PackageLoader) TranspileAll() error {
	// Create output directory for external packages
	vendorDir := filepath.Join(pl.outputDir, "vendor")
	if len(pl.packageMapping) > 0 {
		if err := pl.removeStaleGeneratedVendorCrates(vendorDir); err != nil {
			return err
		}
		if err := os.MkdirAll(vendorDir, 0755); err != nil {
			return fmt.Errorf("failed to create vendor directory: %v", err)
		}
	}

	// The packages of one program share the cases of the interface-value
	// helpers. The project generator ends this once the main package and
	// the shared crate are written.
	beginProgramAnyCases()
	currentProgramAnyCases.runtimeOps = false
	pl.stdlibInspectsProgramAny = false
	for pkgPath, pkg := range pl.allPackages {
		if isStdlibPackage(pkgPath) && pl.packageMapping[pkgPath] != "" && packageInspectsProgramAnyValues(pkg) {
			pl.stdlibInspectsProgramAny = true
			currentProgramAnyCases.runtimeOps = true
			break
		}
	}
	for pkgPath, pkg := range pl.allPackages {
		if pkgPath != pl.mainPkg.PkgPath && pkg != nil && !isStdlibPackage(pkgPath) {
			currentProgramAnyCases.runtimeOps = true
			break
		}
	}

	// Set the global type info from the main package
	// This gives us access to all type information including imports
	globalTypeInfo := &TypeInfo{
		info: pl.mainPkg.TypesInfo,
		pkg:  pl.mainPkg.Types,
	}
	SetTypeInfo(globalTypeInfo)
	pl.concurrencyDetector = pl.buildWorkspaceConcurrencyDetector()

	// When any stdlib package is transpiled from source, prune unreachable
	// funcs/methods/types in those packages so peripheral declarations pulling
	// in heavy deps (go/ast's reflect printer, filepath's os-based Glob) don't
	// block compilation of the subset the program actually uses.
	pl.sourceStdlibReachable = pl.computeSourceStdlibReachable()
	prevSourceStdlibReachable := sourceStdlibReachable
	SetSourceStdlibReachable(pl.sourceStdlibReachable)
	defer SetSourceStdlibReachable(prevSourceStdlibReachable)
	pl.crossPackageInterfaceImpls = pl.collectCrossPackageInterfaceImpls()
	prevCrossPackageInterfaceImpls := SetCrossPackageInterfaceImpls(pl.crossPackageInterfaceImpls)
	defer SetCrossPackageInterfaceImpls(prevCrossPackageInterfaceImpls)
	pl.packageTypeModules = pl.collectPackageTypeModuleNames()
	pl.collectHelperBindingTypeRenames()
	SetSourceFunctionDeclsByFunc(pl.collectSourceFunctionDeclsByFunc())
	pl.collectSliceElemPtrFacts()

	resetPackageMethodReceiverMutability()
	var allPackageTypes []*types.Package
	for _, pkgPath := range pl.orderedAllPackagePaths() {
		pkg := pl.allPackages[pkgPath]
		if pkg != nil {
			if pkg.TypesInfo != nil && pkg.Types != nil {
				pkgTypeInfo := &TypeInfo{
					info: pkg.TypesInfo,
					pkg:  pkg.Types,
				}
				registerPackageMethodReceiverMutabilityWithTypeInfo(pkg.PkgPath, pkg.Syntax, pkgTypeInfo)
				registerPackageMethodReceiverOriginalReceiver(pkg.PkgPath, pkg.Syntax, pkgTypeInfo)
				collectReceiverHandleMethods(pkg.Syntax, pkgTypeInfo)
			} else {
				registerPackageMethodReceiverMutability(pkg.PkgPath, pkg.Syntax)
			}
			if pkg.Types != nil {
				allPackageTypes = append(allPackageTypes, pkg.Types)
			}
		}
	}
	// With every package's concrete-method mutability registered, decide which
	// interface methods lower to `&mut self` (any implementor mutates through
	// them). Trait defs, impls, and dispatch call sites all consult this.
	registerInterfaceMethodMutableReceivers(allPackageTypes)
	pl.comparableByPackage = pl.collectComparableStructTypesByPackage()
	pl.mapKeyByPackage = pl.collectMapKeyStructTypesByPackage()
	pl.pointerComparableByPackage = pl.collectPointerComparablePointeeTypesByPackage()

	// Transpile external packages first
	for _, pkgPath := range pl.orderedPackagePaths() {
		pkg := pl.allPackages[pkgPath]
		fmt.Fprintf(os.Stderr, "Transpiling package %s...\n", pkgPath)
		if err := pl.transpilePackage(pkg); err != nil {
			fmt.Fprintf(os.Stderr, "Warning: Failed to transpile %s: %v\n", pkgPath, err)
		}
	}

	// Main package is transpiled by the regular ProjectGenerator flow
	// but now with full type information available

	return nil
}

func (pl *PackageLoader) removeStaleGeneratedVendorCrates(vendorDir string) error {
	entries, err := os.ReadDir(vendorDir)
	if os.IsNotExist(err) {
		return nil
	}
	if err != nil {
		return fmt.Errorf("failed to read vendor directory: %v", err)
	}

	currentCrates := map[string]bool{
		sharedStdlibStubCrateName: true,
	}
	for _, crate := range pl.packageMapping {
		currentCrates[crate] = true
	}

	for _, entry := range entries {
		if !entry.IsDir() || currentCrates[entry.Name()] {
			continue
		}
		path := filepath.Join(vendorDir, entry.Name())
		if !isGeneratedVendorCrate(path, entry.Name()) {
			continue
		}
		if err := os.RemoveAll(path); err != nil {
			return fmt.Errorf("failed to remove stale generated crate %s: %v", path, err)
		}
	}
	return nil
}

func isGeneratedVendorCrate(path, crateName string) bool {
	cargo, err := os.ReadFile(filepath.Join(path, "Cargo.toml"))
	if err != nil {
		return false
	}
	cargoText := string(cargo)
	if !strings.Contains(cargoText, fmt.Sprintf("name = %q", crateName)) {
		return false
	}
	if strings.Contains(cargoText, sharedStdlibStubCrateName) {
		return true
	}

	lib, err := os.ReadFile(filepath.Join(path, "lib.rs"))
	if err != nil {
		return false
	}
	return strings.Contains(string(lib), fmt.Sprintf("pub use %s::*;", sharedStdlibStubCrateName))
}

func (pl *PackageLoader) collectSourceFunctionDeclsByFunc() map[*types.Func]sourceFunctionDeclInfo {
	decls := make(map[*types.Func]sourceFunctionDeclInfo)
	parentTypeInfo := GetTypeInfo()
	defer SetTypeInfo(parentTypeInfo)
	for _, pkg := range pl.allPackages {
		if pkg == nil || pkg.TypesInfo == nil {
			continue
		}
		typeInfo := &TypeInfo{
			info: pkg.TypesInfo,
			pkg:  pkg.Types,
		}
		SetTypeInfo(typeInfo)
		boundKinds := genericFunctionBoundKinds(collectPackageFunctions(pkg.Syntax))
		for _, file := range pkg.Syntax {
			for _, decl := range file.Decls {
				fnDecl, ok := decl.(*ast.FuncDecl)
				if !ok {
					continue
				}
				fn, ok := pkg.TypesInfo.Defs[fnDecl.Name].(*types.Func)
				if !ok || fn == nil {
					continue
				}
				decls[fn] = sourceFunctionDeclInfo{
					decl:      fnDecl,
					info:      pkg.TypesInfo,
					boundKind: boundKinds[fnDecl],
				}
			}
		}
	}
	return decls
}

func (pl *PackageLoader) collectComparableStructTypesByPackage() map[string]map[string]bool {
	result := make(map[string]map[string]bool)
	for _, pkgPath := range pl.orderedAllPackagePaths() {
		pkg := pl.allPackages[pkgPath]
		if pkg == nil || pkg.TypesInfo == nil || pkg.Types == nil {
			continue
		}
		typeInfo := &TypeInfo{
			info: pkg.TypesInfo,
			pkg:  pkg.Types,
		}
		comparesInterfaces := false
		for _, file := range pkg.Syntax {
			ast.Inspect(file, func(n ast.Node) bool {
				if sw, ok := n.(*ast.SwitchStmt); ok && sw.Tag != nil && switchComparesInterfaceValues(pkg.TypesInfo, sw) {
					comparesInterfaces = true
				}
				expr, ok := n.(*ast.BinaryExpr)
				if !ok || expr.Op != token.EQL && expr.Op != token.NEQ {
					return true
				}
				markComparableStructTypeByPackage(result, typeInfo.GetType(expr.X))
				markComparableStructTypeByPackage(result, typeInfo.GetType(expr.Y))
				if comparesInterfaceValues(pkg.TypesInfo, expr.X, expr.Y) {
					comparesInterfaces = true
				}
				return true
			})
		}
		if comparesInterfaces {
			// The package compares interface values: each comparable struct
			// it declares can be what they hold (#423).
			if result[pkgPath] == nil {
				result[pkgPath] = make(map[string]bool)
			}
			markBoxableComparableStructs(result[pkgPath], pkg.Types)
		}
	}
	if pl.stdlibInspectsProgramAny {
		// Each comparable struct of the program can be what the library
		// compares.
		for _, pkgPath := range pl.orderedAllPackagePaths() {
			pkg := pl.allPackages[pkgPath]
			if pkg == nil || pkg.Types == nil || isStdlibPackage(pkgPath) {
				continue
			}
			if result[pkgPath] == nil {
				result[pkgPath] = make(map[string]bool)
			}
			markBoxableComparableStructs(result[pkgPath], pkg.Types)
		}
	}
	return result
}

// collectMapKeyStructTypesByPackage finds the structs that a map of another
// package keys by, geo.Point in render's map[geo.Point]int, and among the
// fields of a key, for the package that declares each: its Rust struct needs
// the equality and the order a key needs, as a key of the package's own maps
// does.
func (pl *PackageLoader) collectMapKeyStructTypesByPackage() map[string]map[string]bool {
	result := make(map[string]map[string]bool)
	for _, pkgPath := range pl.orderedAllPackagePaths() {
		pkg := pl.allPackages[pkgPath]
		if pkg == nil || pkg.TypesInfo == nil || pkg.Types == nil {
			continue
		}
		for _, file := range pkg.Syntax {
			ast.Inspect(file, func(n ast.Node) bool {
				mapType, ok := n.(*ast.MapType)
				if !ok {
					return true
				}
				key := mapKeyTypeFromMapType(&TypeInfo{info: pkg.TypesInfo, pkg: pkg.Types}, mapType)
				pl.markForeignMapKeyStructs(result, key, pkg.Types, map[types.Type]bool{})
				return true
			})
		}
	}
	return result
}

// markForeignMapKeyStructs walks the key type typ of a map of package
// from, through arrays and struct fields, and marks each struct that
// another package of the program declares as a key of that package.
func (pl *PackageLoader) markForeignMapKeyStructs(result map[string]map[string]bool, typ types.Type, from *types.Package, visited map[types.Type]bool) {
	if typ == nil {
		return
	}
	typ = types.Unalias(typ)
	if visited[typ] {
		return
	}
	visited[typ] = true
	switch t := typ.(type) {
	case *types.Array:
		pl.markForeignMapKeyStructs(result, t.Elem(), from, visited)
	case *types.Struct:
		for i := 0; i < t.NumFields(); i++ {
			if t.Field(i).Name() != "_" {
				pl.markForeignMapKeyStructs(result, t.Field(i).Type(), from, visited)
			}
		}
	case *types.Named:
		obj := t.Obj()
		if obj == nil || obj.Pkg() == nil || t.TypeArgs().Len() > 0 {
			return
		}
		if owner := obj.Pkg(); owner != from {
			declaring := pl.allPackages[owner.Path()]
			if declaring == nil || declaring.TypesInfo == nil || isStdlibPackage(owner.Path()) && pl.packageMapping[owner.Path()] == "" {
				return
			}
			if result[owner.Path()] == nil {
				result[owner.Path()] = make(map[string]bool)
			}
			markMapKeyStructType(result[owner.Path()], t, &TypeInfo{info: declaring.TypesInfo, pkg: owner})
		}
		pl.markForeignMapKeyStructs(result, t.Underlying(), from, visited)
	}
}

func (pl *PackageLoader) collectPointerComparablePointeeTypesByPackage() map[string]map[string]bool {
	result := make(map[string]map[string]bool)
	for _, pkgPath := range pl.orderedAllPackagePaths() {
		pkg := pl.allPackages[pkgPath]
		if pkg == nil || pkg.TypesInfo == nil {
			continue
		}
		for _, instance := range pkg.TypesInfo.Instances {
			if instance.TypeArgs == nil {
				continue
			}
			for i := 0; i < instance.TypeArgs.Len(); i++ {
				ptr, ok := types.Unalias(instance.TypeArgs.At(i)).(*types.Pointer)
				if !ok {
					continue
				}
				markPointerComparablePointeeByPackage(result, ptr.Elem())
			}
		}
	}
	return result
}

func markComparableStructTypeByPackage(result map[string]map[string]bool, typ types.Type) {
	if typ == nil {
		return
	}
	named, ok := types.Unalias(typ).(*types.Named)
	if !ok || named.Obj() == nil || named.Obj().Pkg() == nil {
		return
	}
	if _, ok := named.Underlying().(*types.Struct); !ok {
		return
	}
	pkgPath := named.Obj().Pkg().Path()
	if result[pkgPath] == nil {
		result[pkgPath] = make(map[string]bool)
	}
	result[pkgPath][named.Obj().Name()] = true
}

func markPointerComparablePointee(dst map[string]bool, typ types.Type) {
	if dst == nil || typ == nil {
		return
	}
	named, ok := types.Unalias(typ).(*types.Named)
	if !ok || named.Obj() == nil {
		return
	}
	if _, ok := named.Underlying().(*types.Struct); !ok {
		return
	}
	dst[named.Obj().Name()] = true
}

func markPointerComparablePointeeByPackage(result map[string]map[string]bool, typ types.Type) {
	if typ == nil {
		return
	}
	named, ok := types.Unalias(typ).(*types.Named)
	if !ok || named.Obj() == nil || named.Obj().Pkg() == nil {
		return
	}
	if _, ok := named.Underlying().(*types.Struct); !ok {
		return
	}
	pkgPath := named.Obj().Pkg().Path()
	if result[pkgPath] == nil {
		result[pkgPath] = make(map[string]bool)
	}
	result[pkgPath][named.Obj().Name()] = true
}

func (pl *PackageLoader) buildWorkspaceConcurrencyDetector() *ConcurrencyDetector {
	workspaceDetector := NewConcurrencyDetector()
	for _, pkgPath := range pl.orderedAllPackagePaths() {
		pkg := pl.allPackages[pkgPath]
		if pkg == nil {
			continue
		}
		pkgDetector := NewConcurrencyDetector()
		pkgDetector.AnalyzeProject(pkg.Syntax)
		workspaceDetector.Merge(pkgDetector)
	}
	return workspaceDetector
}

func (pl *PackageLoader) orderedAllPackagePaths() []string {
	var paths []string
	for pkgPath := range pl.allPackages {
		if isStdlibPackage(pkgPath) && pl.packageMapping[pkgPath] == "" {
			continue
		}
		paths = append(paths, pkgPath)
	}
	sort.Strings(paths)
	return paths
}

func (pl *PackageLoader) orderedPackagePaths() []string {
	mainPkgPath := ""
	if pl.mainPkg != nil {
		mainPkgPath = pl.mainPkg.PkgPath
	}
	var paths []string
	for pkgPath := range pl.allPackages {
		if pkgPath == "main" || pkgPath == mainPkgPath {
			continue
		}
		if isStdlibPackage(pkgPath) && pl.packageMapping[pkgPath] == "" {
			continue
		}
		paths = append(paths, pkgPath)
	}
	sort.Strings(paths)
	return paths
}

func packageModuleNames(pkg *packages.Package) ([]string, []string) {
	if pkg == nil {
		return nil, nil
	}
	var modules []string
	moduleNamesByIndex := make([]string, len(pkg.Syntax))
	for i, astFile := range pkg.Syntax {
		if len(astFile.Decls) == 0 {
			continue
		}
		fileName := packageFileName(pkg, i)
		baseName := strings.TrimSuffix(fileName, ".go")
		if baseName == pkg.Name {
			baseName = "mod" // Avoid name collision
		}
		moduleName := SanitizeRustModuleName(baseName)
		moduleNamesByIndex[i] = moduleName
		modules = append(modules, moduleName)
	}
	return modules, moduleNamesByIndex
}

func (pl *PackageLoader) collectPackageTypeModuleNames() map[string]map[string]string {
	typeModules := make(map[string]map[string]string)
	for _, pkgPath := range pl.orderedAllPackagePaths() {
		pkg := pl.allPackages[pkgPath]
		if pkg == nil || len(pkg.Syntax) == 0 || pl.packageMapping[pkgPath] == "" {
			continue
		}
		_, moduleNamesByIndex := packageModuleNames(pkg)
		pkgState := NewPackageState()
		registerPackageTypeModuleNames(pkgState, pkg.Syntax, moduleNamesByIndex)
		if len(pkgState.TypeModuleNames) > 0 {
			typeModules[pkgPath] = pkgState.TypeModuleNames
		}
	}
	return typeModules
}

// collectHelperBindingTypeRenames records, before any package is written, the
// renamed types of every package, so a dependent that infers a dependency's
// type, as var saved = dep.New() for func New() count, writes it under the
// name its declaration takes (#335).
func (pl *PackageLoader) collectHelperBindingTypeRenames() {
	for _, pkgPath := range pl.orderedAllPackagePaths() {
		pkg := pl.allPackages[pkgPath]
		if pkg == nil || len(pkg.Syntax) == 0 || pkg.TypesInfo == nil || pkg.Types == nil {
			continue
		}
		recordHelperBindingTypeRenames(pl.helperBindingTypeRenames, pkg.Syntax, pkg.TypesInfo)
		// A struct of one package can be printed with %+v by another, so
		// one %+v anywhere gives every package's structs the field names.
		if infoFormatsWithPlusV(pkg.TypesInfo) {
			pl.programFormatsWithPlusV = true
		}
		// A panic in one package can be recovered in another: panic(7) in
		// a dependency, recover().(int) in main.
		if (pkg == pl.mainPkg || pkg.Module != nil) && infoCallsRecover(pkg.TypesInfo) {
			pl.programCallsRecover = true
		}
	}
}

// ProgramCallsRecover reports whether a package of the program calls
// recover.
func (pl *PackageLoader) ProgramCallsRecover() bool {
	return pl.programCallsRecover
}

// ProgramFormatsWithPlusV reports whether a package of the program formats
// with %+v.
func (pl *PackageLoader) ProgramFormatsWithPlusV() bool {
	return pl.programFormatsWithPlusV
}

func (pl *PackageLoader) collectSliceElemPtrFacts() {
	pl.withEachPackageTypeContext(func(pkg *packages.Package) {
		registerSliceElemPtrFactsFromFiles(pkg.Syntax)
	})
}

func (pl *PackageLoader) withEachPackageTypeContext(fn func(*packages.Package)) {
	parentCtx := GetTranspileContext()
	parentTypeInfo := GetTypeInfo()
	defer SetTranspileContext(parentCtx)
	defer SetTypeInfo(parentTypeInfo)

	for _, pkgPath := range pl.orderedAllPackagePaths() {
		pkg := pl.allPackages[pkgPath]
		if pkg == nil || len(pkg.Syntax) == 0 || pkg.TypesInfo == nil || pkg.Types == nil {
			continue
		}
		pkgTypeInfo := &TypeInfo{
			info: pkg.TypesInfo,
			pkg:  pkg.Types,
		}
		pkgState := NewPackageState()
		session := NewTranspileSession(pkgTypeInfo, pl.packageMapping)
		session.PackageTypeModuleNames = pl.packageTypeModules
		session.HelperBindingTypeRenames = pl.helperBindingTypeRenames
		session.ProgramFormatsWithPlusV = pl.programFormatsWithPlusV
		session.ProgramCallsRecover = pl.programCallsRecover
		session.SliceElemPtrReturnFuncNames = pl.sliceElemPtrReturnFuncNames
		session.GoPtrParamFuncNames = pl.goPtrParamFuncNames
		session.GoPtrSlotParamFuncNames = pl.goPtrSlotParamFuncNames
		session.GoPtrReturnFuncNames = pl.goPtrReturnFuncNames
		session.SliceElemPtrFields = pl.sliceElemPtrFields
		session.GoPtrArrayFields = pl.goPtrArrayFields
		session.GeneratedGoPtrFields = pl.generatedGoPtrFields
		SetTranspileContext(&TranspileContext{
			Session:        session,
			Package:        pkgState,
			PackageMapping: pl.packageMapping,
		})
		SetTypeInfo(pkgTypeInfo)
		fn(pkg)
	}
}

// transpilePackage transpiles a single package
func (pl *PackageLoader) transpilePackage(pkg *packages.Package) error {
	if len(pkg.Syntax) == 0 {
		return fmt.Errorf("no syntax trees for package %s", pkg.PkgPath)
	}

	crateName := pl.packageMapping[pkg.PkgPath]
	if crateName == "" {
		return fmt.Errorf("no crate name for package %s", pkg.PkgPath)
	}

	outputDir := filepath.Join(pl.outputDir, "vendor", crateName)
	if err := os.RemoveAll(outputDir); err != nil {
		return fmt.Errorf("failed to remove prior output directory: %v", err)
	}
	if err := os.MkdirAll(outputDir, 0755); err != nil {
		return fmt.Errorf("failed to create output directory: %v", err)
	}

	// Create TypeInfo for this package
	pkgTypeInfo := &TypeInfo{
		info: pkg.TypesInfo,
		pkg:  pkg.Types,
	}

	if shared := currentProgramAnyCases; shared != nil {
		previousPackage, previousIsStandardLibrary := shared.currentPackage, shared.currentPackageIsStandardLibrary
		shared.currentPackage = pkg.PkgPath
		shared.currentPackageIsStandardLibrary = pl.isSourceStdlibPackage(pkg.PkgPath)
		delete(shared.written, pkg.PkgPath)
		defer func() {
			shared.currentPackage = previousPackage
			shared.currentPackageIsStandardLibrary = previousIsStandardLibrary
		}()
	}

	parentDetector := GetConcurrencyDetector()
	concurrencyDetector := pl.concurrencyDetector
	if concurrencyDetector == nil {
		concurrencyDetector = NewConcurrencyDetector()
		concurrencyDetector.AnalyzeProject(pkg.Syntax)
	}
	SetConcurrencyDetector(concurrencyDetector)
	defer SetConcurrencyDetector(parentDetector)

	parentCtx := GetTranspileContext()
	pkgState := NewPackageState()
	pkgState.FunctionNameOverrides = assignPackageFunctionNames(pkg.Syntax)
	pkgState.GlobalNameOverrides = assignPackageGlobalNameOverrides(pkg.Syntax, pkgState.FunctionNameOverrides)
	pkgState.MethodNameOverrides = assignPackageMethodNames(pkg.Syntax, pkgTypeInfo)
	pkgState.ConstantNameOverrides = assignPackageConstantNames(pkg.Syntax)
	pkgState.MethodsByType = collectPackageMethods(pkg.Syntax)
	pkgState.JsonDecodeSupportNeeded = packageNeedsJsonDecodeSupport(pkg.Syntax, pkgTypeInfo)
	session := NewTranspileSession(pkgTypeInfo, pl.packageMapping)
	session.PackageTypeModuleNames = pl.packageTypeModules
	session.HelperBindingTypeRenames = pl.helperBindingTypeRenames
	session.ProgramFormatsWithPlusV = pl.programFormatsWithPlusV
	session.ProgramCallsRecover = pl.programCallsRecover
	session.SliceElemPtrReturnFuncNames = pl.sliceElemPtrReturnFuncNames
	session.GoPtrParamFuncNames = pl.goPtrParamFuncNames
	session.GoPtrSlotParamFuncNames = pl.goPtrSlotParamFuncNames
	session.GoPtrReturnFuncNames = pl.goPtrReturnFuncNames
	session.SliceElemPtrFields = pl.sliceElemPtrFields
	session.GoPtrArrayFields = pl.goPtrArrayFields
	session.GeneratedGoPtrFields = pl.generatedGoPtrFields
	SetTranspileContext(&TranspileContext{
		Session:                 session,
		Package:                 pkgState,
		PackageMapping:          pl.packageMapping,
		UsePackageExternalStubs: true,
	})
	pkgCtx := GetTranspileContext()
	defer SetTranspileContext(parentCtx)
	parentTypeInfo := GetTypeInfo()
	SetTypeInfo(pkgTypeInfo)
	defer SetTypeInfo(parentTypeInfo)
	packageAnalysis := analyzeTranspileFiles(pkg.Syntax, pkgTypeInfo)
	packageAnalysis.recordCrossPackageInterfaceImpls(pkg.PkgPath)
	pkgState.MapKeyStructTypes = packageAnalysis.mapKeyStructTypes
	for name := range pl.mapKeyByPackage[pkg.PkgPath] {
		if pkgState.MapKeyStructTypes == nil {
			pkgState.MapKeyStructTypes = make(map[string]bool)
		}
		pkgState.MapKeyStructTypes[name] = true
	}
	pkgState.ComparableStructTypes = make(map[string]bool)
	for name := range packageAnalysis.comparableStructTypes {
		pkgState.ComparableStructTypes[name] = true
	}
	for name := range pl.comparableByPackage[pkg.PkgPath] {
		pkgState.ComparableStructTypes[name] = true
	}
	pkgState.PointerComparablePointeeTypes = make(map[string]bool)
	for name := range packageAnalysis.pointerComparablePointees {
		pkgState.PointerComparablePointeeTypes[name] = true
	}
	for name := range pl.pointerComparableByPackage[pkg.PkgPath] {
		pkgState.PointerComparablePointeeTypes[name] = true
	}

	// Generate lib.rs with all modules
	var libRs strings.Builder
	modules, moduleNamesByIndex := packageModuleNames(pkg)
	usePackageHelpers := len(modules) > 1
	if pkgCtx != nil {
		pkgCtx.UsePackageHelpers = usePackageHelpers
	}
	pkgState.ImportedInterfaceImpls = packageAnalysis.importedInterfaceImpls
	pkgState.ImportedPointerInterfaceImpls = packageAnalysis.importedPointerInterfaceImpls
	pkgInterfaces := collectPackageInterfaceDecls(pkg.Syntax)
	pkgState.ExternalLocalInterfaceImpls = packageAnalysis.externalLocalInterfaceImpls(pkgInterfaces)
	pkgState.ExternalLocalInterfaceImpls = mergeExternalLocalInterfaceImpls(pkgState.ExternalLocalInterfaceImpls, stubTypeInterfaceImpls(pkg.Types, pkgInterfaces, pl.allPackages))
	registerPackageTypeModuleNames(pkgState, pkg.Syntax, moduleNamesByIndex)
	registerPackageTypeFactsFromFiles(pkg.Syntax)
	registerFunctionSignaturesFromFiles(pkg.Syntax)
	registerSliceElemPtrFactsFromFiles(pkg.Syntax)
	pkgState.FunctionBoundKinds = genericFunctionBoundKinds(collectPackageFunctions(pkg.Syntax))
	pkgState.LocalInterfaceGoValueClone = collectLocalInterfaceGoValueCloneTypes(pkg.Syntax, pkgState.FunctionBoundKinds)
	pkgState.LocalInterfaceGoComparable = collectLocalInterfaceGoComparableTypes(pkg.Syntax)
	pkgState.LocalInterfaceMapKeyTypes = collectLocalInterfaceMapKeyTypes(pkg.Syntax)

	var generatedModules []generatedRustModule
	var initModules []generatedInitModule
	packageImports := NewImportTracker()

	// Process each file in the package
	for i, astFile := range pkg.Syntax {
		if len(astFile.Decls) == 0 {
			continue // Skip empty files
		}

		moduleName := moduleNamesByIndex[i]

		// Transpile with the package's type info and global package mapping
		if pkgCtx != nil {
			pkgCtx.CurrentModuleName = moduleName
		}
		rustCode, fileImports, _ := TranspileWithMapping(astFile, pkg.Fset, pkgTypeInfo, pl.packageMapping)
		rustCode = prefixDotImportedCrateUses(rustCode, astFile, pl.packageMapping)
		if fileImports != nil {
			for imp := range fileImports.needs {
				packageImports.Add(imp)
			}
		}
		if moduleHasPackageInitAll(rustCode) {
			initFeatures := packageInitFeaturesForFile(astFile)
			initModules = append(initModules, generatedInitModule{
				moduleName:       moduleName,
				initFunctionName: "__go_init_all",
				hasGlobals:       initFeatures.hasGlobals,
				hasInitFunctions: initFeatures.hasInitFunctions,
			})
		}

		moduleFile := filepath.Join(outputDir, SanitizeRustModuleFileName(moduleName)+".rs")
		generatedModules = append(generatedModules, generatedRustModule{
			name:     moduleName,
			path:     moduleFile,
			rustCode: rustCode,
		})
	}
	siblingItemImports := packageSiblingItemImports(pkg.Syntax, moduleNamesByIndex, pkgTypeInfo)

	helpersNeeded := usePackageHelpers && pkgState.Helpers.HasAnyOmittingSharedStdlibHelpers()
	initDependencyCrates := packageDependencyCrates(pkg.Imports, crateName, pl.packageMapping)
	cargoDependencyCrates := addGeneratedCrateDependencies(initDependencyCrates, crateName, pkgState.GeneratedCrateDependencies)

	// Generate lib.rs
	if goSliceModeEnabled() {
		libRs.WriteString(goSliceVecMacro)
	}
	if helpersNeeded {
		libRs.WriteString(fmt.Sprintf("include!(\"%s\");\n", packageHelperIncludeFile))
	}
	libRs.WriteString(fmt.Sprintf("pub use %s::*;\n", sharedStdlibStubCrateName))
	for _, mod := range modules {
		libRs.WriteString(fmt.Sprintf("pub mod %s;\n", mod))
	}
	if len(modules) > 0 {
		libRs.WriteString("\n")
		for _, mod := range modules {
			libRs.WriteString(fmt.Sprintf("pub use %s::*;\n", mod))
		}
	}
	writeLibraryPackageInitAll(&libRs, initDependencyCrates, initModules, packageInitPlanForModules(pkg.Syntax, moduleNamesByIndex, pkgTypeInfo), stubIoEOFRegistration(pkg.PkgPath, pkgState))

	// Write lib.rs
	libRsPath := filepath.Join(outputDir, "lib.rs")
	if err := os.WriteFile(libRsPath, []byte(cellSpellingForMode(libRs.String())), 0644); err != nil {
		return fmt.Errorf("failed to write lib.rs: %v", err)
	}

	for _, module := range generatedModules {
		var helpers *HelperTracker
		if helpersNeeded {
			helpers = pkgState.Helpers
		}
		var siblingImports []string
		if siblingItemImports != nil {
			siblingImports = siblingItemImports[module.name]
		}
		rustCode := prefixExternalPackageModuleImports(module.rustCode, module.name, modules, helpers, siblingImports, siblingItemImports != nil)
		rustCode = compactHomogeneousVecLiterals(rustCode, goSliceModeEnabled())
		if err := os.WriteFile(module.path, []byte(cellSpellingForMode(rustCode)), 0644); err != nil {
			return fmt.Errorf("failed to write module %s: %v", module.name, err)
		}
	}

	if helpersNeeded {
		helperPath := filepath.Join(outputDir, packageHelperIncludeFile)
		helperCode := pkgState.Helpers.GenerateHelperModuleOmittingSharedStdlibHelpers()
		if err := os.WriteFile(helperPath, []byte(cellSpellingForMode(helperCode)), 0644); err != nil {
			return fmt.Errorf("failed to write package helper module: %v", err)
		}
	}

	// Generate Cargo.toml
	cargoToml := fmt.Sprintf(`[package]
name = "%s"
version = "0.1.0"
edition = "2021"

[lib]
name = "%s"
path = "lib.rs"
`, crateName, crateName)
	cargoDependencyCrates = addSharedStdlibStubCrateDependency(cargoDependencyCrates)
	needsNum := packageImports.needs["num::Complex"] || generatedRustModulesContain(generatedModules, "num::Complex")
	needsSerdeJSON := generatedRustModulesContain(generatedModules, "serde_json::") || generatedRustModulesContain(generatedModules, "pub use serde_json")
	needsGosyn := generatedRustModulesContain(generatedModules, "gosyn::")
	if needsNum || needsSerdeJSON || needsGosyn || len(cargoDependencyCrates) > 0 {
		cargoToml += "\n[dependencies]\n"
		if needsNum {
			cargoToml += "num = \"0.4\"\n"
		}
		if needsSerdeJSON {
			cargoToml += "serde_json = { version = \"1\", features = [\"raw_value\"] }\n"
		}
		if needsGosyn {
			cargoToml += "gosyn = \"0.2.9\"\n"
		}
		for _, depCrate := range cargoDependencyCrates {
			cargoToml += fmt.Sprintf("%s = { path = \"../%s\" }\n", depCrate, depCrate)
		}
	}

	cargoPath := filepath.Join(outputDir, "Cargo.toml")
	if err := os.WriteFile(cargoPath, []byte(cargoToml), 0644); err != nil {
		return fmt.Errorf("failed to write Cargo.toml: %v", err)
	}

	pl.packageStates[pkg.PkgPath] = pkgState
	return nil
}

func generatedRustModulesContain(modules []generatedRustModule, needle string) bool {
	for _, module := range modules {
		if strings.Contains(module.rustCode, needle) {
			return true
		}
	}
	return false
}

func prefixExternalPackageModuleImports(rustCode, selfModule string, moduleNames []string, helpers *HelperTracker, siblingItemImports []string, usePreciseSiblingImports bool) string {
	if usePreciseSiblingImports {
		rustCode = prefixSiblingItemImports(rustCode, siblingItemImports)
	} else {
		rustCode = prefixSiblingModuleImports(rustCode, selfModule, moduleNames)
	}
	if helpers != nil && helpers.HasAny() {
		rustCode = prefixPackageHelperImports(rustCode, helpers, true)
	}
	return trimExtraRustTrailingNewlines(prefixSharedStdlibStubImport(rustCode))
}

func prefixSharedStdlibStubImport(rustCode string) string {
	importLine := fmt.Sprintf("use %s::*;\n", sharedStdlibStubCrateName)
	if strings.TrimSpace(rustCode) == "" {
		return importLine
	}
	return importLine + "\n" + rustCode
}

func addSharedStdlibStubCrateDependency(crateNames []string) []string {
	seen := make(map[string]bool, len(crateNames)+1)
	for _, crateName := range crateNames {
		if crateName == "" {
			continue
		}
		seen[crateName] = true
	}
	seen[sharedStdlibStubCrateName] = true
	result := make([]string, 0, len(seen))
	for crateName := range seen {
		result = append(result, crateName)
	}
	sort.Strings(result)
	return result
}

func packageFileName(pkg *packages.Package, index int) string {
	if index < len(pkg.CompiledGoFiles) {
		return filepath.Base(pkg.CompiledGoFiles[index])
	}
	return fmt.Sprintf("file%d.go", index)
}

func packageDependencyCrates(imports map[string]*packages.Package, currentCrate string, packageMapping map[string]string) []string {
	seen := make(map[string]bool)
	for importPath := range imports {
		crateName, ok := packageMapping[importPath]
		if !ok || crateName == "" || crateName == currentCrate {
			continue
		}
		seen[crateName] = true
	}
	crateNames := make([]string, 0, len(seen))
	for crateName := range seen {
		crateNames = append(crateNames, crateName)
	}
	sort.Strings(crateNames)
	return crateNames
}

func addGeneratedCrateDependencies(dependencyCrates []string, currentCrate string, generated map[string]bool) []string {
	seen := make(map[string]bool, len(dependencyCrates))
	for _, crateName := range dependencyCrates {
		if crateName == "" {
			continue
		}
		seen[crateName] = true
	}
	for crateName := range generated {
		if crateName == "" || crateName == currentCrate || seen[crateName] {
			continue
		}
		seen[crateName] = true
	}
	result := make([]string, 0, len(seen))
	for crateName := range seen {
		result = append(result, crateName)
	}
	sort.Strings(result)
	return result
}

// goPathToRustCrate converts a Go import path to a Rust-compatible crate name
func (pl *PackageLoader) goPathToRustCrate(goPath string) string {
	return RustCrateNameForGoImportPath(goPath)
}

// GetPackageMapping returns the package mapping
func (pl *PackageLoader) GetPackageMapping() map[string]string {
	return pl.packageMapping
}

func (pl *PackageLoader) GetPackageTypeModuleNames() map[string]map[string]string {
	return pl.packageTypeModules
}

func (pl *PackageLoader) GetHelperBindingTypeRenames() map[string]map[string]string {
	return pl.helperBindingTypeRenames
}

func (pl *PackageLoader) GetSourceStdlibReachable() map[types.Object]bool {
	return pl.sourceStdlibReachable
}

func (pl *PackageLoader) GetGoPtrParamFuncNames() map[string]map[int]string {
	return pl.goPtrParamFuncNames
}

func (pl *PackageLoader) GetGoPtrSlotParamFuncNames() map[string]map[int]string {
	return pl.goPtrSlotParamFuncNames
}

func (pl *PackageLoader) GetGoPtrReturnFuncNames() map[string]map[int]goPtrResultInfo {
	return pl.goPtrReturnFuncNames
}

func (pl *PackageLoader) GetGeneratedGoPtrFields() map[string]bool {
	return pl.generatedGoPtrFields
}

func (pl *PackageLoader) GetGoPtrArrayFields() map[string]goPtrArrayFieldInfo {
	return pl.goPtrArrayFields
}

// RetranslatePackagesMissingSharedAnyCases writes again every dependency
// whose interface-value helpers were written before a package translated
// after it added a case they should carry. A dependency is translated before
// the packages that import it, so this is the first moment the full set is
// known. Call it once the main package has been translated.
//
// GO2RUST_RETRANSLATE_ALL_PACKAGES=1 translates every dependency again
// whether or not it is missing a case. Comparing that output with a normal
// run checks that translating a package twice gives the same result.
func (pl *PackageLoader) RetranslatePackagesMissingSharedAnyCases() {
	shared := currentProgramAnyCases
	if shared == nil {
		return
	}
	retranslateAll := os.Getenv("GO2RUST_RETRANSLATE_ALL_PACKAGES") == "1"
	for _, pkgPath := range pl.orderedPackagePaths() {
		pkg := pl.allPackages[pkgPath]
		if pkg == nil || pl.packageStates[pkgPath] == nil {
			continue
		}
		if !retranslateAll && !shared.packageIsMissingCases(pkgPath) {
			continue
		}
		fmt.Fprintf(os.Stderr, "Transpiling package %s again with the interface cases of the whole program...\n", pkgPath)
		if err := pl.transpilePackage(pkg); err != nil {
			fmt.Fprintf(os.Stderr, "Warning: Failed to transpile %s: %v\n", pkgPath, err)
		}
	}
}

func (pl *PackageLoader) GetPackageStates() []*PackageState {
	states := make([]*PackageState, 0, len(pl.packageStates))
	for _, pkgPath := range pl.orderedPackagePaths() {
		if state := pl.packageStates[pkgPath]; state != nil {
			states = append(states, state)
		}
	}
	return states
}

func (pl *PackageLoader) GetConcurrencyDetector() *ConcurrencyDetector {
	return pl.concurrencyDetector
}

// GetMainPackage returns the main package with all type info
func (pl *PackageLoader) GetMainPackage() *packages.Package {
	return pl.mainPkg
}

// GetMainAST returns the AST files from the main package
func (pl *PackageLoader) GetMainAST() []*ast.File {
	if pl.mainPkg == nil {
		return nil
	}
	return pl.mainPkg.Syntax
}

// GetMainASTByPath returns the main package AST files keyed by normalized file path.
func (pl *PackageLoader) GetMainASTByPath() map[string]*ast.File {
	astByPath := make(map[string]*ast.File)
	if pl.mainPkg == nil {
		return astByPath
	}
	for i, astFile := range pl.mainPkg.Syntax {
		if i >= len(pl.mainPkg.CompiledGoFiles) {
			continue
		}
		astByPath[pl.normalizePackageFilePath(pl.mainPkg.CompiledGoFiles[i])] = astFile
	}
	return astByPath
}

func (pl *PackageLoader) normalizePackageFilePath(path string) string {
	if filepath.IsAbs(path) {
		return normalizeFilePath(path)
	}
	cleanPath := filepath.Clean(path)
	cleanWorkDir := filepath.Clean(pl.workDir)
	if cleanWorkDir == "." || cleanWorkDir == "" {
		return normalizeFilePath(cleanPath)
	}
	if cleanPath == cleanWorkDir || strings.HasPrefix(cleanPath, cleanWorkDir+string(filepath.Separator)) {
		return normalizeFilePath(cleanPath)
	}
	return normalizeFilePath(filepath.Join(cleanWorkDir, cleanPath))
}

// GetMainImports returns the import mapping for the main package
func (pl *PackageLoader) GetMainImports() map[string]string {
	imports := make(map[string]string)
	if pl.mainPkg == nil {
		return imports
	}

	// Build import map from package imports
	for path, pkg := range pl.mainPkg.Imports {
		if pkg == nil {
			continue
		}
		// Use the package name as the key
		name := pkg.Name
		if name == "" {
			// Default to last component of path
			parts := strings.Split(path, "/")
			name = parts[len(parts)-1]
		}
		imports[name] = path
	}

	return imports
}

// GetTypeInfo returns the global type info from the main package
func (pl *PackageLoader) GetTypeInfo() *TypeInfo {
	if pl.mainPkg == nil {
		return nil
	}
	return &TypeInfo{
		info: pl.mainPkg.TypesInfo,
		pkg:  pl.mainPkg.Types,
	}
}
