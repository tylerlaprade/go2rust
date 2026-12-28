// Command go2rust translates a Go program to Rust by the rules
// in package rules: each Go package becomes a Rust crate, each Go
// file a module of it.
//
//	go2rust [-runtime dir] [-cache dir] <package dir> <output dir>
package main

import (
	"bytes"
	"cmp"
	"crypto/sha256"
	"errors"
	"flag"
	"fmt"
	"go/ast"
	"go/token"
	"go/types"
	"io/fs"
	"maps"
	"os"
	"os/exec"
	"path/filepath"
	"runtime"
	"slices"
	"sort"
	"strings"
	"sync"
	"unicode"
	"unicode/utf8"

	"golang.org/x/text/unicode/norm"
	"golang.org/x/tools/go/packages"

	"go2rust/facts"
	"go2rust/order"
	"go2rust/rules"
)

func main() {
	rt := flag.String("runtime", "", "with -cache, use the runtime crate in this folder instead of writing it there")
	cache := flag.String("cache", "", "keep the packages a program imports in this folder, for programs to share, instead of writing them to the output")
	covered := flag.String("targets", "", "the systems and processors the Rust is for, as GOOS/GOARCH,... (default: every supported one the Go program compiles for)")
	force := flag.Bool("force", false, "write over changes made in the output folder")
	plain := flag.Bool(plainGo, true, "where a package has functions in assembly, translate the Go version it builds with the tag "+plainGo)
	flag.Usage = usage
	flag.Parse()
	if flag.NArg() != 2 {
		usage()
		os.Exit(2)
	}
	var targets []string
	if *covered != "" {
		targets = strings.Split(*covered, ",")
	}
	if *cache == "" && *rt != "" || *cache != "" && *force {
		fmt.Fprintln(os.Stderr, "go2rust: -runtime needs -cache, and -force is for an output without -cache")
		os.Exit(2)
	}
	var err error
	if *cache != "" {
		err = run(flag.Arg(0), flag.Arg(1), *rt, *cache, targets, *plain)
	} else {
		err = runWhole(flag.Arg(0), flag.Arg(1), "", targets, *force, *plain)
	}
	if err != nil {
		fmt.Fprintln(os.Stderr, "go2rust:", err)
		os.Exit(1)
	}
}

func usage() {
	fmt.Fprint(os.Stderr, `usage: go2rust [flags] <Go folder> <output folder>

Translates a Go module, or one package and what it uses, to Rust:

  go2rust . ../program-in-rust

`)
	flag.PrintDefaults()
}

func run(srcDir, outDir, rtDir, cacheDir string, named []string, allowPlainGo bool) error {
	return eachTarget(named, func(targets []string) ([]*translator, formatterProgram, error) {
		return translateFor(srcDir, outDir, rtDir, cacheDir, targets, allowPlainGo)
	})
}

func eachTarget(named []string, translate func(targets []string) ([]*translator, formatterProgram, error)) error {
	targets := named
	if len(named) == 0 {
		targets = everyTarget
	}
	var leftOut []*notCompiled
	for {
		translators, formatter, err := translate(targets)
		if err == nil {
			reportLeftOut(leftOut)
			reportPlainGo(translators)
			reportUncovered(translators, translators[0].build.tags)
			return writeCrates(translators, formatter)
		}
		failed := targetsNotCompiled(err)
		if len(failed) == 0 {
			return err
		}
		leftOut = append(leftOut, failed...)
		if len(named) > 0 {
			printCompileErrors(failed)
			return err
		}
		if len(leftOut) == len(everyTarget) {
			printCompileErrors(leftOut)
			return errors.New("the Go program does not compile for any system go2rust supports, with cgo off")
		}
		targets = slices.DeleteFunc(slices.Clone(targets), func(target string) bool {
			return slices.ContainsFunc(failed, func(f *notCompiled) bool { return f.target == target })
		})
	}
}

func translateFor(srcDir, outDir, rtDir, cacheDir string, targets []string, allowPlainGo bool) ([]*translator, formatterProgram, error) {
	translators, formatter, err := planForTargets(srcDir, rtDir, cacheDir, targets, allowPlainGo)
	if err != nil {
		return nil, formatter, err
	}
	outDir, _ = filepath.Abs(outDir)
	return translators, formatter, translatePlanned(translators, outDir)
}

func translatePlanned(translators []*translator, outDir string) error {
	current := currentCrates(translators)
	targets := make([]string, len(translators))
	for i, t := range translators {
		targets[i] = t.target
	}
	return forEach(targets, func(i int, target string) error {
		translators[i].current = current
		return translators[i].program(outDir)
	})
}

func planForTargets(srcDir, rtDir, cacheDir string, targets []string, allowPlainGo bool) ([]*translator, formatterProgram, error) {
	cacheDir, err := filepath.Abs(cacheDir)
	if err != nil {
		return nil, formatterProgram{}, err
	}
	if rtDir == "" {
		rtDir = filepath.Join(cacheDir, "gort")
		if err := copyRuntime(rtDir); err != nil {
			return nil, formatterProgram{}, err
		}
	}
	rtDir, _ = filepath.Abs(rtDir)
	srcDir, _ = filepath.Abs(srcDir)
	return planCrates(srcDir, rtDir, cacheDir, nil, targets, allowPlainGo)
}

func planTree(srcDir string, tree *outputTree, targets []string, allowPlainGo bool) ([]*translator, formatterProgram, error) {
	return planCrates(srcDir, tree.runtime(), "", tree, targets, allowPlainGo)
}

func planCrates(srcDir, rtDir, cacheDir string, tree *outputTree, targets []string, allowPlainGo bool) ([]*translator, formatterProgram, error) {
	formatter := rustFormatter()
	executable, err := translatorHash()
	if err != nil {
		return nil, formatter, err
	}
	patterns := []string{"."}
	if tree != nil {
		patterns = tree.module.patterns()
	}
	adapters, err := runtimeAdapters(rtDir)
	if err != nil {
		return nil, formatter, err
	}
	if err := checkTargets(targets); err != nil {
		return nil, formatter, err
	}
	if err := useRelease(srcDir); err != nil {
		return nil, formatter, err
	}
	settings := translationSettings(executable, formatter)
	build, err := buildFlagsIn(srcDir)
	if err != nil {
		return nil, formatter, err
	}
	var tests *goTests
	if tree != nil {
		if tests, err = testsIn(srcDir, build, patterns, targets); err != nil {
			return nil, formatter, err
		}
		tree.tests = tests
	}
	graphs, err := sharedPackages(srcDir, rtDir, build, slices.Concat(patterns, sortedPaths(adapters)), targets, tests, allowPlainGo)
	if err != nil {
		return nil, formatter, err
	}
	if tree != nil {
		if err := tree.place(graphs); err != nil {
			return nil, formatter, err
		}
	} else if err := somethingToBuild(graphs, adapters); err != nil {
		return nil, formatter, err
	}
	listed := &listing{fset: token.NewFileSet()}
	translators := make([]*translator, len(targets))
	err = forEach(targets, func(i int, target string) error {
		translators[i] = &translator{target: target, tree: tree, patterns: patterns, rt: rtDir, cache: cacheFor(cacheDir, targets, build), build: graphs[i].build, done: map[string]string{}, crates: map[string]*crate{}, adapters: adapters, settings: settings, srcDir: srcDir, extra: graphs[i].extra, swapped: graphs[i].swapped, plainGo: graphs[i].plainGo, otherProcessors: graphs[i].otherProcessors, inlineBudget: inlineBudget}
		return translators[i].plan(graphs[i].roots, listed)
	})
	return translators, formatter, err
}

func somethingToBuild(graphs []targetGraph, adapters map[string]runtimeAdapter) error {
	path := ""
	for _, graph := range graphs {
		for _, p := range graph.roots {
			if _, ok := adapters[p.PkgPath]; ok {
				continue
			}
			if len(p.GoFiles) > 0 {
				return nil
			}
			path = p.PkgPath
		}
	}
	return nothingToBuild(path)
}

func nothingToBuild(path string) error {
	return fmt.Errorf("%s has no packages that Go builds", path)
}

func (t *translator) load() error {
	extra := t.extra
	pkgs, err := load(packages.LoadAllSyntax|packages.NeedModule|packages.NeedEmbedFiles, t.srcDir, t.target, t.build, t.swapped, slices.Concat(t.patterns, sortedPaths(t.adapters), extra), &t.parsed)
	if err != nil {
		return err
	}
	if err := compileErrors(pkgs, t.target); err != nil {
		return t.withoutReplacingAssembly(err)
	}
	if err := checkCommands(pkgs); err != nil {
		return err
	}
	if err := importLinked(pkgs); err != nil {
		return err
	}
	t.pushed = pushedLinknames(pkgs)
	pkgs = slices.DeleteFunc(pkgs, func(p *packages.Package) bool {
		if slices.Contains(extra, p.PkgPath) {
			t.shared = append(t.shared, p)
			return true
		}
		return false
	})
	pkgs = slices.DeleteFunc(pkgs, func(p *packages.Package) bool { return len(p.GoFiles) == 0 })
	t.infos = map[*types.Package]*types.Info{}
	packages.Visit(slices.Concat(pkgs, t.shared), nil, func(p *packages.Package) { t.infos[p.Types] = p.TypesInfo })
	if t.unwritten, err = t.missingFromTheRuntime(slices.Concat(pkgs, t.shared)); err != nil {
		return err
	}
	t.ownFiles(pkgs)
	t.roots = pkgs
	t.read = t.crateKeys(slices.Concat(pkgs, t.shared), t.pushed, t.parsedSource)
	return nil
}

func (t *translator) withoutReplacingAssembly(failed error) error {
	replaced := append(slices.Clone(t.plainGo), t.otherProcessors...)
	if len(replaced) == 0 {
		return failed
	}
	build, err := buildFlagsIn(t.srcDir)
	if err != nil {
		return err
	}
	pkgs, err := load(packages.LoadAllSyntax|packages.NeedModule, t.srcDir, t.target, build, nil, slices.Concat(t.patterns, sortedPaths(t.adapters)), &sync.Map{})
	if err != nil {
		return err
	}
	if err := compileErrors(pkgs, t.target); err != nil {
		return err
	}
	var broken *notCompiled
	errors.As(failed, &broken)
	return fmt.Errorf("the Go that replaces the assembly of %s does not compile for %s: %s", strings.Join(replaced, ", "), t.target, strings.Join(broken.errs, "\n"))
}

func (t *translator) program(outDir string) error {
	if err := t.load(); err != nil {
		return err
	}
	adapters := t.adapters
	var program []*packages.Package
	for _, p := range t.roots {
		if _, ok := adapters[p.PkgPath]; !ok {
			program = append(program, p)
			continue
		}
		if _, err := t.translate(p, ""); err != nil {
			return err
		}
		t.runtimeSources = append(t.runtimeSources, p)
	}
	sort.Slice(t.runtimeSources, func(i, j int) bool { return t.runtimeSources[i].PkgPath < t.runtimeSources[j].PkgPath })
	for _, p := range program {
		if _, err := t.translate(p, outDir); err != nil {
			return err
		}
	}
	for _, p := range t.shared {
		if _, err := t.translate(p, ""); err != nil {
			return err
		}
	}
	t.roots, t.shared = nil, nil
	if t.tree != nil && !t.tree.tests.none() {
		clear(t.infos)
		if err := t.translateTests(); err != nil {
			return err
		}
	}
	t.runtimeSources, t.infos = nil, nil
	t.parsed.Clear()
	return nil
}

type runtimeAdapter struct {
	file, text string
}

func runtimeAdapters(rtDir string) (map[string]runtimeAdapter, error) {
	root := filepath.Join(rtDir, "adapters")
	adapters := map[string]runtimeAdapter{}
	err := filepath.WalkDir(root, func(path string, d fs.DirEntry, err error) error {
		if err != nil {
			if errors.Is(err, fs.ErrNotExist) && path == root {
				return fs.SkipAll
			}
			return err
		}
		if d.IsDir() || filepath.Ext(path) != ".rs" {
			return nil
		}
		rel, err := filepath.Rel(root, path)
		if err != nil {
			return err
		}
		text, err := os.ReadFile(path)
		if err != nil {
			return err
		}
		adapters[filepath.ToSlash(strings.TrimSuffix(rel, ".rs"))] = runtimeAdapter{file: path, text: string(text)}
		return nil
	})
	return adapters, err
}

func sortedPaths[V any](byPath map[string]V) []string {
	paths := make([]string, 0, len(byPath))
	for path := range byPath {
		paths = append(paths, path)
	}
	sort.Strings(paths)
	return paths
}

type translator struct {
	target    string
	crates    map[string]*crate
	rt, cache string
	tree      *outputTree
	patterns  []string
	// done maps a package path to its crate's directory.
	done map[string]string
	// pushed are functions packages implement for others (see
	// pushedLinknames).
	pushed                   map[string]string
	adapters                 map[string]runtimeAdapter
	runtimeSources           []*packages.Package
	translated               map[string]bool
	excluded                 map[string]bool
	roots, shared            []*packages.Package
	settings                 string
	srcDir                   string
	build                    buildFlags
	extra                    []string
	swapped                  swappedFiles
	otherProcessors, plainGo []string
	unwritten                map[string]bool
	planned, read            map[string]string
	current                  map[string]bool
	parsed                   sync.Map
	infos                    map[*types.Package]*types.Info
	initTasks                map[string]bool
	inlineBudget             int
}

// pushedLinknames are the functions a package implements for another
// package, which declares them without a body: os's
//
//	//go:linkname net_newUnixFile net.newUnixFile
//	func net_newUnixFile(fd int, name string) *File { … }
//
// implements net's func newUnixFile(fd int, name string) *os.File. The
// map goes from the declared function, "net.newUnixFile", to the one
// that implements it, "os.net_newUnixFile".
func pushedLinknames(pkgs []*packages.Package) map[string]string {
	pushed := map[string]string{}
	packages.Visit(pkgs, nil, func(p *packages.Package) {
		bodies := map[string]bool{}
		for _, f := range p.Syntax {
			for _, d := range f.Decls {
				if fd, ok := d.(*ast.FuncDecl); ok && fd.Recv == nil && fd.Body != nil {
					bodies[fd.Name.Name] = true
				}
			}
		}
		for _, f := range p.Syntax {
			for _, cg := range f.Comments {
				for _, c := range cg.List {
					fields, ok := rules.Linkname(c.Text)
					if !ok || len(fields) != 2 || !bodies[fields[0]] {
						continue
					}
					target := fields[1]
					slash := strings.LastIndex(target, "/")
					dot := strings.Index(target[slash+1:], ".")
					if dot >= 0 && target[:slash+1+dot] != p.PkgPath {
						pushed[target] = p.PkgPath + "." + fields[0]
					}
				}
			}
		}
	})
	return pushed
}

func (t *translator) nameTheImplementations(p *packages.Package) error {
	inAssembly, err := assemblyOf(p)
	if err != nil {
		return err
	}
	from := directivesIn(p)
	for _, f := range p.Syntax {
		inAssembly.giveAddresses(f, from.imports)
		for _, d := range f.Decls {
			if decl, ok := d.(*ast.GenDecl); ok && decl.Tok == token.VAR {
				for _, spec := range decl.Specs {
					v := spec.(*ast.ValueSpec)
					for _, n := range v.Names {
						if text, ok := from.imports[n.Name]; ok {
							if v.Doc == nil {
								v.Doc = &ast.CommentGroup{}
							}
							v.Doc.List = append(v.Doc.List, &ast.Comment{Slash: n.Pos(), Text: text})
						}
						if text, ok := from.linknames[n.Name]; ok && len(v.Values) == 0 && !t.unwritten[p.PkgPath+"."+n.Name] {
							if v.Doc == nil {
								v.Doc = &ast.CommentGroup{}
							}
							v.Doc.List = append(v.Doc.List, &ast.Comment{Slash: n.Pos(), Text: text})
						}
					}
				}
			}
			fd, ok := d.(*ast.FuncDecl)
			if !ok || fd.Recv != nil || fd.Body != nil {
				continue
			}
			text := t.implementation(p, inAssembly, from, fd)
			if t.unwritten[p.PkgPath+"."+fd.Name.Name] {
				text = rules.WithoutABody
			}
			if text != "" {
				addDirective(&fd.Doc, fd, text)
			}
		}
	}
	return nil
}

type packageDirectives struct {
	linknames, imports map[string]string
}

func directivesIn(p *packages.Package) packageDirectives {
	from := packageDirectives{linknames: map[string]string{}, imports: map[string]string{}}
	for _, f := range p.Syntax {
		for _, cg := range f.Comments {
			for _, c := range cg.List {
				if fields, ok := rules.Linkname(c.Text); ok && len(fields) == 2 {
					from.linknames[fields[0]] = c.Text
				}
				if fields, ok := directive(c.Text, cgoImport); ok && len(fields) == 3 {
					if local, ok := strings.CutPrefix(fields[0], p.Name+"."); ok {
						from.imports[local] = c.Text
					} else {
						from.imports[fields[0]+"_trampoline"] = c.Text
					}
				}
			}
		}
	}
	return from
}

func (t *translator) implementation(p *packages.Package, inAssembly assembly, from packageDirectives, fd *ast.FuncDecl) string {
	name := fd.Name.Name
	behind := inAssembly.goFunctionBehind(name, p.PkgPath)
	if fields, linked := rules.Linkname(from.linknames[name]); linked {
		behind = fields[1]
	}
	if native := nativeOfTheRuntime(p, behind); native != "" {
		return rules.RuntimeFunction + native
	}
	if t.hasLinkname(p, fd) {
		return ""
	}
	if text, ok := from.imports[name]; ok {
		return text
	}
	if impl, ok := t.pushed[p.PkgPath+"."+name]; ok {
		return linkname + name + " " + impl
	}
	if text, ok := from.linknames[name]; ok {
		return text
	}
	if behind != "" {
		return linkname + name + " " + behind
	}
	return ""
}

const (
	linkname  = "//go:linkname "
	cgoImport = "//go:cgo_import_dynamic "
)

func directive(comment, prefix string) ([]string, bool) {
	rest, ok := strings.CutPrefix(comment, prefix)
	return strings.Fields(rest), ok
}

func (t *translator) hasLinkname(p *packages.Package, fd *ast.FuncDecl) bool {
	if fd.Doc == nil {
		return false
	}
	for _, c := range fd.Doc.List {
		own := p.PkgPath + "." + fd.Name.Name
		if target, ok := rules.LinknameTarget(c.Text, fd.Name.Name); ok && (target != own || t.pushed[own] == "") {
			return true
		}
	}
	return false
}

// translate writes a package's crate, after its imports'. The main
// package goes to outDir; the others to the cache.
func (t *translator) translate(p *packages.Package, outDir string) (string, error) {
	if dir, ok := t.done[p.ID]; ok {
		return dir, nil
	}
	if rules.NativePackage(p.PkgPath) {
		return t.native(p)
	}
	var deps []string
	paths := make([]string, 0, len(p.Imports))
	for path := range p.Imports {
		paths = append(paths, path)
	}
	sort.Strings(paths)
	for _, path := range paths {
		if path == "unsafe" {
			continue
		}
		// An import of a standard library package's vendored module
		// (golang.org/x/net/http2/hpack in net/http) is the package
		// vendor/golang.org/x/...: crates go by the package's path.
		imp := p.Imports[path]
		if _, err := t.translate(imp, ""); err != nil {
			return "", err
		}
		deps = append(deps, imp.PkgPath)
	}
	sort.Strings(deps)
	dir := outDir
	if dir == "" {
		dir = t.dir(p.ID)
	}
	rust := t.sourceDir(p.ID, dir)
	if t.current[dir] {
		if t.read[p.PkgPath] != t.planned[p.PkgPath] {
			return "", fmt.Errorf("%s for %s is not what was listed when its crate was found current: its sources changed during the translation, so run it again", p.PkgPath, t.target)
		}
		t.done[p.ID] = dir
		return dir, nil
	}
	if err := os.MkdirAll(dir, 0o755); err != nil {
		return "", err
	}
	if err := t.nameTheImplementations(p); err != nil {
		return "", err
	}
	if err := writeEmbeds(p, rust); err != nil {
		return "", err
	}
	// gc's order of calls and reads, made explicit in the Go first.
	order.Package(p.TypesInfo, p.Types, p.Syntax)
	f := facts.Compute(p.TypesInfo, p.Syntax)
	e := rules.New(f, p.Types)
	var mods []string
	c := &crate{fset: p.Fset, files: map[string]rustFile{}, key: t.read[p.PkgPath]}
	symbols := p.PkgPath
	if isCommand(p) {
		// gc names a command's functions main.f, whatever its path.
		symbols = "main"
	}
	c.funcs = nameFuncs(symbolPrefix(symbols), p.Name, p.Syntax, p.TypesInfo)
	tables := ""
	for i, file := range p.Syntax {
		goFile := p.CompiledGoFiles[i]
		if isTestMain(p) {
			goFile = testMainFile
		}
		name := moduleName(goFile)
		mods = append(mods, name)
		translated, fileTables := e.File(file)
		tables += fileTables
		if p.Name != "main" {
			translated = withInlineMarks(translated, file, t.inlineBudget)
		}
		text, err := withComments(translated, p.Fset, file, t.parsedSource)
		if err != nil {
			return "", err
		}
		c.files[name+".rs"] = rustFile{text: text, goFile: goFile}
		if p.ForTest != "" {
			if c.filePaths == nil {
				c.filePaths = map[string]string{}
			}
			c.filePaths[name] = t.rel(dir, filepath.Join(rust, name+".rs"))
		}
	}
	tables += e.TypeLists()
	isMain := isCommand(p)
	inits, startPackages := deps, ""
	if isMain {
		inits = nil
		for _, q := range t.runtimeSources {
			inits = append(inits, q.PkgPath)
		}
		started, err := t.packagesToStart(p)
		if err != nil {
			return "", err
		}
		if isTestMain(p) {
			if len(started) == 0 {
				started = append([]string{testingPackage}, t.withoutAdapters(deps)...)
			}
			startPackages = rules.StartTestedPackages(started)
		} else {
			startPackages = rules.StartPackages(started)
		}
		if startPackages == "" {
			inits = append(inits, t.withoutAdapters(deps)...)
		}
	}
	adapter := ""
	if a, ok := t.adapters[p.PkgPath]; ok {
		adapter = t.rel(dir, a.file)
	}
	shapes, shapesOf, shapeCrates := t.shapes(p.Types)
	root := e.CrateRoot(mods, c.filePaths, tables, initOrder(p), inits, startPackages, adapter, shapes, shapesOf)
	c.literalDepth = literalDepth(p.TypesInfo, p.Syntax)
	if isMain {
		godebug, err := t.godebugOf(p)
		if err != nil {
			return "", err
		}
		if isTestMain(p) {
			root += rules.TestProgramEntry(godebug.version, godebug.chosen)
		} else {
			root += rules.ProgramEntry(godebug.version, godebug.chosen)
		}
	}
	rootFile := "lib.rs"
	if isMain {
		rootFile = "main.rs"
	}
	var rusts []string
	for _, m := range mods {
		rusts = append(rusts, m+".rs")
	}
	if tables != "" {
		rusts = append(rusts, rules.TypeTablesFile)
		c.files[rules.TypeTablesFile] = rustFile{text: rules.TypeTables(tables)}
	}
	if startPackages != "" {
		rusts = append(rusts, rules.StartPackagesFile)
		c.files[rules.StartPackagesFile] = rustFile{text: startPackages}
	}
	root += linesSection(append(rusts, rootFile), c.filePaths)
	c.rootFile = rootFile
	c.files[rootFile] = rustFile{text: root}
	all := map[string]string{}
	var below func(q *packages.Package)
	below = func(q *packages.Package) {
		for _, imp := range q.Imports {
			path := imp.PkgPath
			if _, seen := all[path]; seen || path == "unsafe" {
				continue
			}
			all[path] = t.done[imp.ID]
			// A native package's crate is the runtime's module; what
			// its Go source imports is not translated.
			if !rules.NativePackage(path) {
				below(imp)
			}
		}
	}
	below(p)
	if isMain {
		for _, q := range t.runtimeSources {
			all[q.PkgPath] = t.done[q.PkgPath]
			below(q)
		}
	}
	for path, text := range shapeCrates {
		held, err := t.shapeCrate(p, path, text, all)
		if err != nil {
			return "", err
		}
		all[path] = held
		if c.shapes == nil {
			c.shapes = map[string]string{}
		}
		c.shapes[filepath.Join(held, "lib.rs")] = text
		c.shapes[filepath.Join(held, "Cargo.toml")] = t.crates[held].manifest
	}
	texts := []string{root, t.adapters[p.PkgPath].text}
	for _, name := range rusts {
		texts = append(texts, c.files[name].text)
	}
	c.deps = namedCrates(all, texts...)
	c.name = rules.CrateName(p.PkgPath)
	if onlyForTests(p) {
		c.name = testCrateName(p)
	} else if isMain && t.tree != nil {
		c.name = t.tree.names[p.PkgPath]
	}
	t.crates[dir] = c
	t.done[p.ID] = dir
	return dir, nil
}

func (t *translator) withoutAdapters(paths []string) []string {
	return slices.DeleteFunc(slices.Clone(paths), func(path string) bool { _, adapted := t.adapters[path]; return adapted })
}

// sourcesIndex records, in a crate's directory, a hash of each Rust
// file's text as the rules wrote it, before rustfmt.
const sourcesIndex = ".go2rust-sources"

// writeRust writes a crate's Rust files and formats them with rustfmt,
// when it is installed. A file whose text is the same as the last time
// is left alone, so that cargo, which goes by modification times, does
// not rebuild a standard library crate for every program.
func writeRust(dir, crateName, rootFile string, files, filePaths map[string]string, lines map[string]*fileLines, manifest string, shapes map[string]string, formatter formatterProgram, keys []string) error {
	_, index := readSourcesIndex(dir)
	names := make([]string, 0, len(files))
	for name := range files {
		names = append(names, name)
	}
	slices.SortFunc(names, func(a, b string) int {
		return cmp.Or(rootsLast(a, b, rootFile), cmp.Compare(a, b))
	})
	made := map[string]string{}
	var changed []string
	var entries []string
	for _, name := range names {
		table := lines[name]
		made[name] = fmt.Sprintf("%x", sha256.Sum256([]byte(strings.Join([]string{
			tableFormat, formatter.version, crateName, fmt.Sprintf("%#v", *table),
			files[name],
		}, "\n"))))
		tableName := filepath.Base(tablePath(name))
		if index[name].made == made[name] && index[tableName].made == made[name] && index[name].holds(dir, name) && index[tableName].holds(dir, tableName) {
			entries = append(entries, index[name].line(name), index[tableName].line(tableName))
			continue
		}
		changed = append(changed, name)
	}
	complete := true
	ownCopies := map[string]bool{}
	writeFiles := func(changed []string) error {
		work, err := os.MkdirTemp(dir, ".go2rust-writing-*")
		if err != nil {
			return err
		}
		defer os.RemoveAll(work)
		var written []string
		placed := map[string][]word{}
		for _, name := range changed {
			path := filepath.Join(work, name)
			var text string
			text, placed[name] = takeExpressionMarks(files[name])
			if name == rootFile {
				text = keepOwnCopies(text, filePaths, ownCopies)
			}
			if err := os.WriteFile(path, []byte(text), 0o644); err != nil {
				return err
			}
			written = append(written, path)
		}
		if formatter.path != "" {
			if err := formatEachFileOnce(formatter.path, work, rootFile, written); err != nil {
				fmt.Fprintf(os.Stderr, "go2rust: rustfmt in %s: %v\n", dir, err)
				complete = false
			}
		}
		for _, name := range changed {
			b, err := os.ReadFile(filepath.Join(work, name))
			if err != nil {
				return err
			}
			text, table, err := stripMarks(string(b), crateName, lines[name], placed[name])
			if err != nil {
				fmt.Fprintf(os.Stderr, "go2rust: %s: %v\n", filepath.Join(dir, name), err)
			}
			tableName := filepath.Base(tablePath(name))
			rustName := name
			if other, ok := filePaths[strings.TrimSuffix(name, ".rs")]; ok {
				held, err := os.ReadFile(filepath.Join(dir, other))
				if err == nil && string(held) != text {
					ownCopies[strings.TrimSuffix(name, ".rs")] = true
				} else {
					rustName = other
				}
			}
			for file, content := range map[string][]byte{rustName: []byte(text), tableName: table} {
				if err := os.MkdirAll(filepath.Dir(filepath.Join(dir, file)), 0o755); err != nil {
					return err
				}
				if err := install(filepath.Join(dir, file), content); err != nil {
					return err
				}
				if complete {
					entries = append(entries, indexEntry{made[name], fmt.Sprintf("%x", sha256.Sum256(content))}.line(file))
				}
			}
		}
		return nil
	}
	modules := slices.DeleteFunc(slices.Clone(changed), func(name string) bool { return name == rootFile })
	for _, batch := range [][]string{modules, changed[len(modules):]} {
		if len(batch) == 0 {
			continue
		}
		if err := writeFiles(batch); err != nil {
			return err
		}
	}
	if err := install(filepath.Join(dir, "Cargo.toml"), []byte(manifest)); err != nil {
		return err
	}
	installed := map[string]string{"Cargo.toml": manifest}
	maps.Copy(installed, shapes)
	for name, text := range installed {
		h := fmt.Sprintf("%x", sha256.Sum256([]byte(text)))
		entries = append(entries, indexEntry{h, h}.line(name))
	}
	sort.Strings(entries)
	if complete {
		for i, key := range keys {
			entries = slices.Insert(entries, i, keyLine+key)
		}
	}
	return install(filepath.Join(dir, sourcesIndex), []byte(strings.Join(entries, "\n")+"\n"))
}

type indexEntry struct {
	made, written string
}

func (e indexEntry) line(name string) string {
	return name + " " + e.made + " " + e.written
}

func (e indexEntry) holds(dir, name string) bool {
	b, err := os.ReadFile(filepath.Join(dir, name))
	return err == nil && e.written == fmt.Sprintf("%x", sha256.Sum256(b))
}

func readSourcesIndex(dir string) ([]string, map[string]indexEntry) {
	var keys []string
	index := map[string]indexEntry{}
	b, err := os.ReadFile(filepath.Join(dir, sourcesIndex))
	if err != nil {
		return keys, index
	}
	for _, line := range strings.Split(string(b), "\n") {
		if key, ok := strings.CutPrefix(line, keyLine); ok {
			keys = append(keys, key)
		} else if f := strings.Fields(line); len(f) == 3 {
			index[f[0]] = indexEntry{f[1], f[2]}
		}
	}
	return keys, index
}

func installCompilerFlags(dir, rt string) error {
	positions, err := os.ReadFile(filepath.Join(rt, "positions", "cargo-config.toml"))
	if err != nil {
		return err
	}
	platform, err := os.ReadFile(filepath.Join(rt, ".cargo", "config.toml"))
	if err != nil {
		return err
	}
	config := append(positions, platform...)
	cargo := filepath.Join(dir, ".cargo")
	if err := os.MkdirAll(cargo, 0o755); err != nil {
		return err
	}
	path := filepath.Join(cargo, "config.toml")
	if held, err := os.ReadFile(path); err == nil && bytes.HasPrefix(held, config) {
		return nil
	}
	return install(path, config)
}

func install(path string, content []byte) error {
	if held, err := os.ReadFile(path); err == nil && bytes.Equal(held, content) {
		return nil
	}
	unfinished, err := os.CreateTemp(filepath.Dir(path), ".go2rust-installing-*")
	if err != nil {
		return err
	}
	_, err = unfinished.Write(content)
	if closeErr := unfinished.Close(); err == nil {
		err = closeErr
	}
	if err == nil {
		err = os.Chmod(unfinished.Name(), 0o644)
	}
	if err == nil {
		err = os.Rename(unfinished.Name(), path)
	}
	if err != nil {
		os.Remove(unfinished.Name())
	}
	return err
}

type formatterProgram struct {
	path, version string
}

func rustFormatter() formatterProgram {
	path, err := exec.LookPath("rustfmt")
	if err != nil {
		return formatterProgram{version: "none"}
	}
	out, err := exec.Command(path, "--version").Output()
	if err != nil {
		return formatterProgram{path: path, version: "unknown"}
	}
	return formatterProgram{path: path, version: strings.TrimSpace(string(out))}
}

func formatEachFileOnce(rustfmt, dir, rootFile string, changed []string) error {
	config := filepath.Join(dir, "rustfmt.toml")
	if err := os.WriteFile(config, []byte("newline_style = \"Unix\"\n"), 0o644); err != nil {
		return err
	}
	style := []string{"--edition", "2021", "--config-path", config}
	rootPath := filepath.Join(dir, rootFile)
	rootChanged := false
	var modules []string
	for _, path := range changed {
		if path == rootPath {
			rootChanged = true
		} else {
			modules = append(modules, path)
		}
	}
	long := map[string]longFile{}
	for _, path := range changed {
		b, err := os.ReadFile(path)
		if err != nil {
			return err
		}
		if text, pieces := takeLongRuns(string(b), statementsAtOnce); len(pieces) > 0 {
			long[path] = longFile{string(b), pieces}
			if err := os.WriteFile(path, []byte(text), 0o644); err != nil {
				return err
			}
		}
	}
	format := func(text string) (string, error) { return formatText(rustfmt, dir, text, style) }
	var modulesErr, rootErr error
	if len(modules) > 0 {
		out, err := exec.Command(rustfmt, append(style, modules...)...).CombinedOutput()
		if err != nil {
			modulesErr = fmt.Errorf("%w\n%s", err, out)
		}
	}
	if rootChanged {
		rootErr = rewriteFile(rootPath, format)
	}
	err := errors.Join(modulesErr, rootErr)
	for path, file := range long {
		if err == nil {
			err = rewriteFile(path, func(text string) (string, error) { return putLongRunsBack(text, file.pieces, format) })
		}
	}
	if err != nil {
		for path, file := range long {
			if writeErr := os.WriteFile(path, []byte(file.text), 0o644); writeErr != nil {
				err = errors.Join(err, writeErr)
			}
		}
	}
	return err
}

type longFile struct {
	text   string
	pieces []string
}

func rewriteFile(path string, change func(string) (string, error)) error {
	b, err := os.ReadFile(path)
	if err != nil {
		return err
	}
	text, err := change(string(b))
	if err != nil {
		return err
	}
	return os.WriteFile(path, []byte(text), 0o644)
}

func formatText(rustfmt, dir, text string, style []string) (string, error) {
	var formatted, problems bytes.Buffer
	cmd := exec.Command(rustfmt, style...)
	cmd.Dir = dir
	cmd.Stdin = strings.NewReader(text)
	cmd.Stdout = &formatted
	cmd.Stderr = &problems
	if err := cmd.Run(); err != nil {
		return "", fmt.Errorf("%w\n%s", err, problems.Bytes())
	}
	return formatted.String(), nil
}

// tablePath is a Rust file's table of Go lines: x.rs's is x.lines.
func tablePath(rustFile string) string {
	return strings.TrimSuffix(rustFile, ".rs") + ".lines"
}

// writeIfChanged writes a file unless it already holds the text.
func writeIfChanged(path, text string) error {
	if b, err := os.ReadFile(path); err == nil && string(b) == text {
		return nil
	}
	return os.WriteFile(path, []byte(text), 0o644)
}

// initOrder is the package's variable initializations in Go's order.
func initOrder(p *packages.Package) []*types.Initializer {
	return p.TypesInfo.InitOrder
}

func moduleName(path string) string {
	base := strings.TrimSuffix(filepath.Base(path), ".go")
	if name := base + rules.ModuleSuffix; token.IsIdentifier(name) && norm.NFC.IsNormalString(name) && !strings.HasPrefix(name, "__") {
		return name
	}
	var name strings.Builder
	name.WriteString("__")
	for i := 0; i < len(base); i++ {
		c := base[i]
		if c >= 'a' && c <= 'z' || c >= 'A' && c <= 'Z' || c >= '0' && c <= '9' {
			name.WriteByte(c)
		} else {
			fmt.Fprintf(&name, "_%02x", c)
		}
	}
	return name.String() + rules.ModuleSuffix
}

func goVersion() string {
	v := strings.TrimSpace(os.Getenv("GO2RUST_GO_VERSION"))
	if v == "" {
		v = "go"
	}
	return v
}

var lintsOfGoPackages = map[string]string{
	"crypto/internal/fips140/mldsa": "confusable_idents",
	"encoding/gob":                  "unused_comparisons",
	"internal/runtime/maps":         "unused_comparisons",
	"internal/strconv":              "mixed_script_confusables",
	"math/cmplx":                    "mixed_script_confusables",
	"net":                           "unused_comparisons",
	"net/http/internal/http2":       "unused_comparisons",
	"runtime/pprof":                 "unconditional_recursion",
}

func (t *translator) manifest(dir string, versions []*crate, targets, all []string) string {
	var b strings.Builder
	name, rootFile := versions[0].name, versions[0].rootFile
	fmt.Fprintf(&b, "[package]\nname = %q\nversion = \"0.1.0\"\nedition = \"2021\"\n", name)
	if t.tree != nil {
		b.WriteString(oneTarget)
	}
	b.WriteString("\n")
	if rootFile == "main.rs" {
		fmt.Fprintf(&b, "build = %q\n", t.rel(dir, filepath.Join(t.rt, "positions", "build.rs")))
		fmt.Fprintf(&b, "[[bin]]\nname = %q\npath = %q\n", name, rootFile)
	} else {
		fmt.Fprintf(&b, "[lib]\npath = %q\n", rootFile)
	}
	if t.tree.testsByRunner(dir) {
		b.WriteString("test = false\n")
		if rootFile != "main.rs" {
			b.WriteString("doctest = false\n")
		}
	}
	b.WriteString("\n")
	users := map[string][]string{}
	dirs := map[string]string{}
	for i, c := range versions {
		for path, dep := range c.deps {
			users[path] = append(users[path], targets[i])
			dirs[path] = dep
		}
	}
	tables := map[string]string{cfgFor(targets, all): fmt.Sprintf("gort = { path = %q }\n", t.rel(dir, t.rt))}
	for _, path := range sortedPaths(dirs) {
		renamed := ""
		if filepath.Dir(dirs[path]) == t.tree.testsFolder() {
			renamed = fmt.Sprintf("package = %q, ", filepath.Base(dirs[path]))
		}
		tables[cfgFor(users[path], all)] += fmt.Sprintf("%s = { %spath = %q }\n", rules.CrateName(path), renamed, t.rel(dir, dirs[path]))
	}
	if t.tree.vendors(dir) {
		b.WriteString("[lints.rust]\nunused_assignments = \"allow\"\n")
		if lint, ok := lintsOfGoPackages[t.tree.libraryPath(dir)]; ok {
			fmt.Fprintf(&b, "%s = \"allow\"\n", lint)
		}
		b.WriteString("\n")
	}
	var dependencies []string
	for _, cfg := range sortedPaths(tables) {
		heading := "[dependencies]"
		if cfg != "" {
			heading = fmt.Sprintf("[target.'cfg(%s)'.dependencies]", cfg)
		}
		dependencies = append(dependencies, heading+"\n"+tables[cfg])
	}
	b.WriteString(strings.Join(dependencies, "\n"))
	if rootFile == "main.rs" {
		fmt.Fprintf(&b, "\n[build-dependencies]\ngort-positions = { path = %q }\n", t.rel(dir, filepath.Join(t.rt, "positions")))
		if t.tree == nil {
			// The program is a workspace of its own, whatever directory it
			// is written under.
			b.WriteString(positionsProfile + "\n[workspace]\n" + profiles)
		}
	}
	return b.String()
}

const positionsProfile = "\n[profile.release.package.gort-positions]\nopt-level = 2\n"

// Go's integer arithmetic wraps on overflow.
const profiles = "\n[profile.dev]\noverflow-checks = false\ndebug = \"line-tables-only\"\n\n[profile.release]\noverflow-checks = false\ndebug = \"line-tables-only\"\nstrip = \"symbols\"\n"

const longestProgramName = 65

func crateIdent(s string) string {
	name := strings.Map(func(r rune) rune {
		if r == '_' || unicode.IsLetter(r) || unicode.IsDigit(r) {
			return r
		}
		return '_'
	}, norm.NFC.String(s))
	if len(name) > longestProgramName {
		name = rules.Shortened(s, longestProgramName)
	}
	first, _ := utf8.DecodeRuneInString(name)
	if strings.Trim(name, "_") == "" || unicode.IsDigit(first) {
		return "go_" + name
	}
	return name
}

func relPath(from, to string) string {
	start, end := from, to
	if runtime.GOOS != "windows" {
		start, end = withoutLinks(from), withoutLinks(to)
	}
	if r, err := filepath.Rel(start, end); err == nil && !strings.HasPrefix(filepath.ToSlash(r), "../../../../../") {
		return filepath.ToSlash(r)
	}
	return filepath.ToSlash(to)
}

func folderBelow(srcDir string, p *packages.Package) (string, error) {
	from, err := filepath.Abs(srcDir)
	if err != nil {
		return "", err
	}
	below, err := filepath.Rel(withoutLinks(from), withoutLinks(filepath.Dir(p.GoFiles[0])))
	return "./" + filepath.ToSlash(below), err
}

func withoutLinks(path string) string {
	if real, err := filepath.EvalSymlinks(path); err == nil {
		return real
	}
	parent := filepath.Dir(path)
	if parent == path {
		return path
	}
	return filepath.Join(withoutLinks(parent), filepath.Base(path))
}

// native writes the crate of a native package: the runtime library's
// module for it, under the package's crate name.
func (t *translator) native(p *packages.Package) (string, error) {
	dir := t.dir(p.PkgPath)
	if err := os.MkdirAll(dir, 0o755); err != nil {
		return "", err
	}
	mod := strings.NewReplacer("/", "_", ".", "_").Replace(p.PkgPath)
	lib := fmt.Sprintf("// The Go package %s is implemented by hand in the runtime library.\npub use gort::native::%s::*;\n\npub fn init() {}\n", p.PkgPath, mod)
	c := &crate{name: rules.CrateName(p.PkgPath), native: lib}
	c.manifest = fmt.Sprintf("[package]\nname = %q\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[lib]\npath = \"lib.rs\"\n\n[dependencies]\ngort = { path = %q }\n", rules.CrateName(p.PkgPath), t.rel(dir, t.rt))
	t.crates[dir] = c
	t.done[p.PkgPath] = dir
	return dir, nil
}

// deepLiterals is the depth of nested slice and map literals past which
// a crate raises rustc's recursion limit.
const deepLiterals = 64

// literalDepth is how deep a package's slice and map literals nest in
// one another, struct and array literals between them not counted.
func literalDepth(info *types.Info, files []*ast.File) int {
	depth := 0
	var visit func(n ast.Node, d int)
	visit = func(n ast.Node, d int) {
		if lit, ok := n.(*ast.CompositeLit); ok {
			if t := info.TypeOf(lit); t != nil {
				switch t.Underlying().(type) {
				case *types.Slice, *types.Map:
					d++
				}
			}
			depth = max(depth, d)
			for _, el := range lit.Elts {
				visit(el, d)
			}
			return
		}
		ast.Inspect(n, func(x ast.Node) bool {
			if x != n {
				if _, ok := x.(*ast.CompositeLit); ok {
					visit(x, d)
					return false
				}
			}
			return true
		})
	}
	for _, f := range files {
		visit(f, 0)
	}
	return depth
}
