// Command go2rust-rules translates a Go program to Rust with the rule
// emitter (package rules): each Go package becomes a Rust crate, each Go
// file a module of it.
//
//	go2rust-rules [-runtime dir] [-cache dir] <package dir> <output dir>
package main

import (
	"crypto/sha256"
	"flag"
	"fmt"
	"go/types"
	"os"
	"os/exec"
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
		Env:  append(os.Environ(), "CGO_ENABLED=0", "GOFLAGS=-tags=purego,math_big_pure_go"),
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
	for _, path := range paths {
		if path == "unsafe" {
			continue
		}
		if _, err := t.translate(p.Imports[path], ""); err != nil {
			return "", err
		}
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
	files := map[string]string{}
	for i, file := range p.Syntax {
		name := moduleName(p.CompiledGoFiles[i])
		mods = append(mods, name)
		files[name+".rs"] = e.File(file)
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
	files[rootFile] = root
	if err := writeRust(dir, files); err != nil {
		return "", err
	}
	// A crate depends on every package below it: its Rust names
	// types that only those packages declare.
	all := map[string]string{}
	var below func(q *packages.Package)
	below = func(q *packages.Package) {
		for path, imp := range q.Imports {
			if _, seen := all[path]; seen || path == "unsafe" {
				continue
			}
			all[path] = t.done[path]
			// A native package's crate is the runtime's module; what
			// its Go source imports is not translated.
			if !nativePackage(path) {
				below(imp)
			}
		}
	}
	below(p)
	if err := writeIfChanged(filepath.Join(dir, "Cargo.toml"), t.cargoToml(p, dir, rootFile, isMain, all)); err != nil {
		return "", err
	}
	t.done[p.PkgPath] = dir
	return dir, nil
}

// sourcesIndex records, in a crate's directory, a hash of each Rust
// file's text as the rules wrote it, before rustfmt.
const sourcesIndex = ".go2rust-sources"

// writeRust writes a crate's Rust files and formats them with rustfmt,
// when it is installed. A file whose text is the same as the last time
// is left alone, so that cargo, which goes by modification times, does
// not rebuild a standard library crate for every program.
func writeRust(dir string, files map[string]string) error {
	index := map[string]string{}
	if b, err := os.ReadFile(filepath.Join(dir, sourcesIndex)); err == nil {
		for _, line := range strings.Split(string(b), "\n") {
			if name, h, ok := strings.Cut(line, " "); ok {
				index[name] = h
			}
		}
	}
	names := make([]string, 0, len(files))
	for name := range files {
		names = append(names, name)
	}
	sort.Strings(names)
	var changed []string
	var lines []string
	for _, name := range names {
		h := fmt.Sprintf("%x", sha256.Sum256([]byte(files[name])))
		lines = append(lines, name+" "+h)
		path := filepath.Join(dir, name)
		if _, err := os.Stat(path); err == nil && index[name] == h {
			continue
		}
		if err := os.WriteFile(path, []byte(files[name]), 0o644); err != nil {
			return err
		}
		changed = append(changed, path)
	}
	if len(changed) > 0 {
		if rustfmt, err := exec.LookPath("rustfmt"); err == nil {
			cmd := exec.Command(rustfmt, append([]string{"--edition", "2021"}, changed...)...)
			if out, err := cmd.CombinedOutput(); err != nil {
				fmt.Fprintf(os.Stderr, "go2rust-rules: rustfmt in %s: %v\n%s", dir, err, out)
			}
		}
	}
	return writeIfChanged(filepath.Join(dir, sourcesIndex), strings.Join(lines, "\n")+"\n")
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
	if err := writeIfChanged(filepath.Join(dir, "lib.rs"), lib); err != nil {
		return "", err
	}
	cargo := fmt.Sprintf("[package]\nname = %q\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[lib]\npath = \"lib.rs\"\n\n[dependencies]\ngort = { path = %q }\n", rules.CrateName(p.PkgPath), relPath(dir, t.rt))
	if err := writeIfChanged(filepath.Join(dir, "Cargo.toml"), cargo); err != nil {
		return "", err
	}
	t.done[p.PkgPath] = dir
	return dir, nil
}
