// Command go2rust-rules translates a Go program to Rust with the rule
// emitter (package rules): each Go package becomes a Rust crate, each Go
// file a module of it.
//
//	go2rust-rules [-runtime dir] [-cache dir] <package dir> <output dir>
package main

import (
	"flag"
	"fmt"
	"go/types"
	"os"
	"path/filepath"
	"sort"
	"strings"

	"golang.org/x/tools/go/packages"

	"go2rust/facts"
	"go2rust/rules"
)

func main() {
	rt := flag.String("runtime", "", "the gort runtime crate (default: rt/ in this repository)")
	cache := flag.String("cache", "", "where translated standard library crates are kept (default: $XDG_CACHE_HOME/go2rust-rules)")
	flag.Parse()
	if flag.NArg() != 2 {
		fmt.Fprintln(os.Stderr, "usage: go2rust-rules [-runtime dir] [-cache dir] <package dir> <output dir>")
		os.Exit(2)
	}
	if err := run(flag.Arg(0), flag.Arg(1), *rt, *cache); err != nil {
		fmt.Fprintln(os.Stderr, "go2rust-rules:", err)
		os.Exit(1)
	}
}

func run(srcDir, outDir, rtDir, cacheDir string) error {
	var err error
	if rtDir == "" {
		rtDir, err = findRuntime()
		if err != nil {
			return err
		}
	}
	rtDir, _ = filepath.Abs(rtDir)
	if cacheDir == "" {
		base, err := os.UserCacheDir()
		if err != nil {
			return err
		}
		cacheDir = filepath.Join(base, "go2rust-rules")
	}
	srcDir, _ = filepath.Abs(srcDir)
	outDir, _ = filepath.Abs(outDir)
	cfg := &packages.Config{
		Mode: packages.LoadAllSyntax,
		Dir:  srcDir,
		Env:  append(os.Environ(), "CGO_ENABLED=0", "GOFLAGS=-tags=purego"),
	}
	pkgs, err := packages.Load(cfg, ".")
	if err != nil {
		return err
	}
	if packages.PrintErrors(pkgs) > 0 {
		return fmt.Errorf("the Go program does not type-check")
	}
	t := &translator{rt: rtDir, cache: cacheDir, done: map[string]string{}}
	for _, p := range pkgs {
		if _, err := t.translate(p, outDir); err != nil {
			return err
		}
	}
	return nil
}

// findRuntime finds rt/ above this command's executable or the working
// directory.
func findRuntime() (string, error) {
	var starts []string
	if exe, err := os.Executable(); err == nil {
		starts = append(starts, filepath.Dir(exe))
	}
	if wd, err := os.Getwd(); err == nil {
		starts = append(starts, wd)
	}
	for _, s := range starts {
		for d := s; d != "/" && d != "."; d = filepath.Dir(d) {
			if _, err := os.Stat(filepath.Join(d, "rt", "Cargo.toml")); err == nil {
				return filepath.Join(d, "rt"), nil
			}
		}
	}
	return "", fmt.Errorf("cannot find the runtime crate rt/: pass -runtime")
}

type translator struct {
	rt, cache string
	// done maps a package path to its crate's directory.
	done map[string]string
}

// nativePackage reports a standard library package implemented by hand
// in the runtime library (rt/src/native) instead of translated: the Go
// runtime itself, and the packages whose Go source reads the Go
// runtime's own memory layouts (type descriptors, map internals).
func nativePackage(path string) bool {
	switch path {
	case "runtime", "reflect", "internal/reflectlite", "internal/abi", "sync", "internal/sync", "sync/atomic",
		"unique", "weak", "iter", "internal/chacha8rand":
		return true
	}
	return strings.HasPrefix(path, "internal/runtime/") || strings.HasPrefix(path, "runtime/")
}

// translate writes a package's crate, after its imports'. The main
// package goes to outDir; the others to the cache.
func (t *translator) translate(p *packages.Package, outDir string) (string, error) {
	if dir, ok := t.done[p.PkgPath]; ok {
		return dir, nil
	}
	if nativePackage(p.PkgPath) {
		return t.native(p)
	}
	var deps []string
	paths := make([]string, 0, len(p.Imports))
	for path := range p.Imports {
		paths = append(paths, path)
	}
	sort.Strings(paths)
	depDirs := map[string]string{}
	for _, path := range paths {
		if path == "unsafe" {
			continue
		}
		dir, err := t.translate(p.Imports[path], "")
		if err != nil {
			return "", err
		}
		depDirs[path] = dir
		deps = append(deps, path)
	}
	dir := outDir
	if dir == "" {
		dir = filepath.Join(t.cache, goVersion(), rules.CrateName(p.PkgPath))
	}
	if err := os.MkdirAll(dir, 0o755); err != nil {
		return "", err
	}
	f := facts.Compute(p.TypesInfo, p.Syntax)
	e := rules.New(f, p.Types)
	var mods []string
	for i, file := range p.Syntax {
		name := moduleName(p.CompiledGoFiles[i])
		mods = append(mods, name)
		if err := os.WriteFile(filepath.Join(dir, name+".rs"), []byte(e.File(file)), 0o644); err != nil {
			return "", err
		}
	}
	isMain := p.Name == "main"
	root := e.CrateRoot(mods, initOrder(p), deps)
	if isMain {
		root += rules.ProgramEntry()
	}
	rootFile := "lib.rs"
	if isMain {
		rootFile = "main.rs"
	}
	if err := os.WriteFile(filepath.Join(dir, rootFile), []byte(root), 0o644); err != nil {
		return "", err
	}
	if err := os.WriteFile(filepath.Join(dir, "Cargo.toml"), []byte(t.cargoToml(p, dir, rootFile, isMain, depDirs)), 0o644); err != nil {
		return "", err
	}
	t.done[p.PkgPath] = dir
	return dir, nil
}

// initOrder is the package's variable initializations in Go's order.
func initOrder(p *packages.Package) []*types.Initializer {
	return p.TypesInfo.InitOrder
}

func moduleName(path string) string {
	base := strings.TrimSuffix(filepath.Base(path), ".go")
	r := strings.NewReplacer("-", "_", ".", "_")
	return r.Replace(base) + "_go"
}

func goVersion() string {
	v := strings.TrimSpace(os.Getenv("GO2RUST_GO_VERSION"))
	if v == "" {
		v = "go"
	}
	return v
}

func (t *translator) cargoToml(p *packages.Package, dir, rootFile string, isMain bool, deps map[string]string) string {
	var b strings.Builder
	name := rules.CrateName(p.PkgPath)
	if isMain {
		name = crateIdent(filepath.Base(dir))
	}
	fmt.Fprintf(&b, "[package]\nname = %q\nversion = \"0.1.0\"\nedition = \"2021\"\n\n", name)
	if isMain {
		fmt.Fprintf(&b, "[[bin]]\nname = %q\npath = %q\n\n", name, rootFile)
	} else {
		fmt.Fprintf(&b, "[lib]\npath = %q\n\n", rootFile)
	}
	fmt.Fprintf(&b, "[dependencies]\ngort = { path = %q }\n", relPath(dir, t.rt))
	keys := make([]string, 0, len(deps))
	for k := range deps {
		keys = append(keys, k)
	}
	sort.Strings(keys)
	for _, k := range keys {
		fmt.Fprintf(&b, "%s = { path = %q }\n", rules.CrateName(k), relPath(dir, deps[k]))
	}
	if isMain {
		// The program is a workspace of its own, whatever directory it
		// is written under.
		b.WriteString("\n[workspace]\n")
		// Go's integer arithmetic wraps on overflow.
		b.WriteString("\n[profile.dev]\noverflow-checks = false\ndebug = 0\n\n[profile.release]\noverflow-checks = false\n")
	}
	return b.String()
}

func crateIdent(s string) string {
	r := strings.NewReplacer("-", "_", ".", "_")
	return r.Replace(s)
}

func relPath(from, to string) string {
	if r, err := filepath.Rel(from, to); err == nil && !strings.HasPrefix(r, "../../../../../") {
		return r
	}
	return to
}

// native writes the crate of a native package: the runtime library's
// module for it, under the package's crate name.
func (t *translator) native(p *packages.Package) (string, error) {
	dir := filepath.Join(t.cache, goVersion(), rules.CrateName(p.PkgPath))
	if err := os.MkdirAll(dir, 0o755); err != nil {
		return "", err
	}
	mod := strings.NewReplacer("/", "_", ".", "_").Replace(p.PkgPath)
	lib := fmt.Sprintf("// The Go package %s is implemented by hand in the runtime library.\npub use gort::native::%s::*;\n\npub fn init() {}\n", p.PkgPath, mod)
	if err := os.WriteFile(filepath.Join(dir, "lib.rs"), []byte(lib), 0o644); err != nil {
		return "", err
	}
	cargo := fmt.Sprintf("[package]\nname = %q\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[lib]\npath = \"lib.rs\"\n\n[dependencies]\ngort = { path = %q }\n", rules.CrateName(p.PkgPath), relPath(dir, t.rt))
	if err := os.WriteFile(filepath.Join(dir, "Cargo.toml"), []byte(cargo), 0o644); err != nil {
		return "", err
	}
	t.done[p.PkgPath] = dir
	return dir, nil
}
