package main

import (
	"bytes"
	"crypto/sha256"
	_ "embed"
	"errors"
	"fmt"
	"io/fs"
	"maps"
	"net/url"
	"os"
	"os/exec"
	"os/signal"
	"path"
	"path/filepath"
	"regexp"
	"slices"
	"strings"
	"sync"
	"syscall"
	"time"

	"golang.org/x/tools/go/packages"

	"go2rust/rt"
	"go2rust/rules"
)

const (
	libraryDir = "vendor/go"
	filesIndex = ".go2rust-files"
	unfinished = "unfinished"
)

//go:embed go-license.txt
var goLicense []byte

type module struct {
	path, dir string
	source    string
	whole     bool
}

func moduleAt(srcDir string) (module, error) {
	info, err := os.Stat(srcDir)
	if err != nil {
		return module{}, err
	}
	if !info.IsDir() {
		return module{}, fmt.Errorf("%s is a file; name the folder of its package, or the folder of its module's go.mod", srcDir)
	}
	env, err := goOutput(srcDir, "env", "GOMOD", "GOWORK")
	if err != nil {
		return module{}, err
	}
	places := strings.Split(env, "\n")
	if places[0] == "" || places[0] == os.DevNull {
		if len(places) > 1 && places[1] != "" && places[1] != "off" {
			modules, err := goOutput(srcDir, "list", "-m")
			if err != nil {
				return module{}, err
			}
			return module{}, fmt.Errorf("%s is in the workspace %s but in none of its modules; name the folder of one of them: %s", srcDir, places[1], strings.Join(strings.Fields(modules), ", "))
		}
		return module{}, fmt.Errorf("%s is in no Go module; run go mod init <name> there first", srcDir)
	}
	m := module{dir: withoutLinks(filepath.Dir(places[0]))}
	modules, err := goOutput(srcDir, "list", "-m", "-f", "{{.Dir}}\t{{.Path}}")
	if err != nil {
		return module{}, err
	}
	for _, line := range strings.Split(modules, "\n") {
		if dir, name, _ := strings.Cut(line, "\t"); withoutLinks(dir) == m.dir {
			m.path = name
		}
	}
	below, err := filepath.Rel(m.dir, withoutLinks(srcDir))
	if err != nil {
		return module{}, err
	}
	m.whole = below == "."
	if !m.whole {
		m.source = filepath.ToSlash(below)
	}
	return m, nil
}

func goOutput(dir string, args ...string) (string, error) {
	cmd := exec.Command("go", args...)
	cmd.Dir = dir
	var problems bytes.Buffer
	cmd.Stderr = &problems
	out, err := cmd.Output()
	if err != nil {
		return "", fmt.Errorf("go %s: %w\n%s", strings.Join(args, " "), err, problems.String())
	}
	return strings.TrimSpace(string(out)), nil
}

func (m module) patterns() []string {
	if m.whole {
		return []string{"./..."}
	}
	return []string{"."}
}

func (m module) holds(p *packages.Package) bool {
	return p.Module != nil && p.Module.Path == m.path
}

func (m module) below(pkgPath string) string {
	return strings.TrimPrefix(strings.TrimPrefix(pkgPath, m.path), "/")
}

type outputTree struct {
	module     module
	top        string
	dirs       map[string]string
	own        map[string]string
	names      map[string]string
	inGoModule bool
	others     map[string]*packages.Package
	built      map[string][]string
	plain      map[string]string
	overflows  bool
	formatter  formatterProgram
	tests      *goTests
}

func (o *outputTree) runtime() string { return filepath.Join(o.top, libraryDir, "gort") }

func (o *outputTree) library() string { return filepath.Join(o.top, libraryDir, "std") }

func (o *outputTree) libraryPath(dir string) string {
	below, err := filepath.Rel(o.library(), dir)
	if err != nil || !filepath.IsLocal(below) {
		return ""
	}
	return filepath.ToSlash(below)
}

func (o *outputTree) vendors(dir string) bool {
	return o != nil && within(filepath.ToSlash(dir), filepath.ToSlash(filepath.Join(o.top, "vendor")))
}

func (o *outputTree) place(graphs [][]*packages.Package, targets []string) error {
	o.dirs, o.own, o.names = map[string]string{}, map[string]string{}, map[string]string{}
	o.others, o.built = map[string]*packages.Package{}, map[string][]string{}
	commands := map[string]bool{}
	outside := false
	for i, graph := range graphs {
		packages.Visit(graph, nil, func(p *packages.Package) {
			switch {
			case len(p.GoFiles) == 0:
			case o.module.holds(p):
				below := o.module.below(p.PkgPath)
				o.own[p.PkgPath] = below
				o.built[p.PkgPath] = append(o.built[p.PkgPath], targets[i])
				outside = outside || !within(below, o.module.source)
				commands[p.PkgPath] = p.Name == "main"
			case p.Module != nil:
				o.dirs[p.PkgPath] = filepath.Join(o.top, "vendor", filepath.FromSlash(p.PkgPath))
				o.others[p.PkgPath] = p
			default:
				o.dirs[p.PkgPath] = filepath.Join(o.library(), filepath.FromSlash(p.PkgPath))
			}
		})
	}
	if len(o.own) == 0 {
		return nothingToBuild(o.module.path)
	}
	for _, graph := range o.tests.graphs {
		packages.Visit(graph, translatesImports, func(p *packages.Package) {
			switch {
			case len(p.GoFiles) == 0 || p.Module == nil || isTestMain(p):
			case !o.module.holds(p):
				o.dirs[p.PkgPath] = filepath.Join(o.top, "vendor", filepath.FromSlash(p.PkgPath))
				o.others[p.PkgPath] = p
			default:
				tested := rustFolderPath(p)
				if _, own := o.own[tested]; !own {
					below := o.module.below(tested)
					o.tests.folders[tested] = below
					outside = outside || !within(below, o.module.source)
				}
			}
		})
	}
	for tested, below := range o.tests.folders {
		if !outside {
			below = strings.TrimPrefix(strings.TrimPrefix(below, o.module.source), "/")
		}
		o.tests.folders[tested] = below
		o.dirs[tested] = filepath.Join(o.top, filepath.FromSlash(below))
	}
	for pkgPath, below := range o.own {
		if !outside {
			below = strings.TrimPrefix(strings.TrimPrefix(below, o.module.source), "/")
		}
		if first, _, _ := strings.Cut(below, "/"); first == "target" || within(below, "tests/go") {
			return fmt.Errorf("the package %s would be written where Cargo or go2rust keeps files of its own (%s); rename its folder", pkgPath, below)
		}
		o.own[pkgPath] = below
		o.dirs[pkgPath] = filepath.Join(o.top, filepath.FromSlash(below))
	}
	o.placeTests()
	o.nameCommands(commands)
	maps.DeleteFunc(o.built, func(_ string, on []string) bool { return len(on) == len(targets) })
	return nil
}

func within(name, dir string) bool {
	return dir == "" || name == dir || strings.HasPrefix(name, dir+"/")
}

var majorVersion = regexp.MustCompile(`^v[0-9]+$`)

func reservedCrateNames() map[string]bool {
	return map[string]bool{"build": true, "deps": true, "examples": true, "incremental": true, "gort": true, "gort_lines": true, "gort_positions": true}
}

func freeName(name string, taken map[string]bool) string {
	for taken[name] {
		name = "go_" + name
	}
	return name
}

func (o *outputTree) nameCommands(commands map[string]bool) {
	parts := map[string][]string{}
	for pkgPath, command := range commands {
		if command {
			names := strings.Split(pkgPath, "/")
			if len(names) > 1 && majorVersion.MatchString(names[len(names)-1]) {
				names = names[:len(names)-1]
			}
			parts[pkgPath] = names
		}
	}
	names := map[string]string{}
	for length := 1; len(parts) > 0; length++ {
		sharing := map[string][]string{}
		for pkgPath, names := range parts {
			name := crateIdent(strings.Join(names[max(0, len(names)-length):], "_"))
			sharing[name] = append(sharing[name], pkgPath)
		}
		for name, sharers := range sharing {
			if len(sharers) > 1 && slices.ContainsFunc(sharers, func(pkgPath string) bool { return length < len(parts[pkgPath]) }) {
				continue
			}
			for _, pkgPath := range sharers {
				names[pkgPath] = name
				if len(sharers) > 1 {
					names[pkgPath] = crateIdent(rules.Shortened(pkgPath, longestProgramName))
				}
				delete(parts, pkgPath)
			}
		}
	}
	taken := reservedCrateNames()
	for pkgPath := range o.dirs {
		taken[rules.CrateName(pkgPath)] = true
	}
	var renamed []string
	for _, pkgPath := range sortedPaths(names) {
		if taken[names[pkgPath]] {
			renamed = append(renamed, pkgPath)
		} else {
			o.names[pkgPath] = names[pkgPath]
		}
	}
	for _, name := range o.names {
		taken[name] = true
	}
	for _, pkgPath := range renamed {
		name := freeName(names[pkgPath], taken)
		taken[name] = true
		o.names[pkgPath] = name
	}
}

func (t *translator) dir(id string) string {
	if t.tree == nil {
		return filepath.Join(t.cache, rules.CrateName(id))
	}
	if dir, ok := t.tree.dirs[id]; ok {
		return dir
	}
	if dir, ok := t.tree.tests.crates[id]; ok {
		return dir
	}
	return filepath.Join(t.tree.top, libraryDir, "shapes", path.Base(id))
}

func (t *translator) rel(from, to string) string {
	if t.tree != nil {
		if r, err := filepath.Rel(from, to); err == nil {
			return filepath.ToSlash(r)
		}
	}
	return relPath(from, to)
}

func runWhole(srcDir, outDir, savedDir string, named []string, force bool) error {
	srcDir, err := filepath.Abs(srcDir)
	if err != nil {
		return err
	}
	shown := outDir
	outDir, err = filepath.Abs(outDir)
	if err != nil {
		return err
	}
	outDir = withoutLinks(outDir)
	m, err := moduleAt(srcDir)
	if err != nil {
		return err
	}
	if !force {
		if err := untouched(outDir); err != nil {
			return err
		}
	}
	around := goModuleAround(outDir)
	if err := leavesGoPackages(outDir, srcDir, around); err != nil {
		return err
	}
	if savedDir == "" {
		base, err := os.UserCacheDir()
		if err != nil {
			return err
		}
		savedDir = filepath.Join(base, "go2rust", "crates")
	}
	if err := os.MkdirAll(filepath.Dir(outDir), 0o755); err != nil {
		return err
	}
	top, err := os.MkdirTemp(filepath.Dir(outDir), ".go2rust-*")
	if err != nil {
		return err
	}
	defer os.RemoveAll(top)
	defer removeWhenStopped(top)()
	tree := &outputTree{module: m, top: top, inGoModule: around != ""}
	saved := &savedCrates{dir: savedDir}
	translators, err := translateInto(tree, saved, srcDir, named)
	if err != nil {
		return err
	}
	if tree.plain != nil {
		if err := tree.finishPlain(tree.formatter); err != nil {
			return err
		}
	} else {
		if err := saved.keep(translators); err != nil {
			return err
		}
		var targets []string
		for _, t := range translators {
			targets = append(targets, t.target)
		}
		if err := tree.finish(targets); err != nil {
			return err
		}
		if err := tree.versionPackages(translators); err != nil {
			return err
		}
	}
	if err := installTree(top, outDir); err != nil {
		return err
	}
	if err := tree.reportNotBuilt(srcDir); err != nil {
		return err
	}
	if tree.plain != nil {
		tree.reportPlain(shown)
	} else {
		tree.report(shown)
	}
	return nil
}

func translateInto(tree *outputTree, saved *savedCrates, srcDir string, named []string) ([]*translator, error) {
	var translators []*translator
	return translators, eachTarget(named, func(targets []string) ([]*translator, formatterProgram, error) {
		if err := tree.empty(); err != nil {
			return nil, formatterProgram{}, err
		}
		made, formatter, err := planTree(srcDir, tree, targets)
		if err != nil {
			return nil, formatter, err
		}
		outcome, err := plainProgram(made, tree)
		if err != nil {
			return nil, formatter, err
		}
		if outcome.files != nil {
			tree.plain, tree.overflows, tree.formatter = outcome.files, outcome.overflows, formatter
			return made, formatter, nil
		}
		if outcome.changed {
			if made, formatter, err = planTree(srcDir, tree, targets); err != nil {
				return nil, formatter, err
			}
		}
		if err := planTrimmed(made, targets); err != nil {
			return nil, formatter, err
		}
		if err := saved.restore(made); err != nil {
			return nil, formatter, err
		}
		translators = made
		return made, formatter, translatePlanned(made, "")
	})
}

func removeWhenStopped(dir string) func() {
	stopped := make(chan os.Signal, 1)
	signal.Notify(stopped, os.Interrupt, syscall.SIGTERM)
	go func() {
		if _, ok := <-stopped; ok {
			for range 100 {
				if os.RemoveAll(dir) == nil {
					break
				}
			}
			os.Exit(1)
		}
	}()
	return func() {
		signal.Stop(stopped)
		close(stopped)
	}
}

func (o *outputTree) empty() error {
	if err := os.RemoveAll(o.top); err != nil {
		return err
	}
	if o.inGoModule {
		if err := writeBelow(o.top, "go.mod", []byte(outputGoModule)); err != nil {
			return err
		}
	}
	return copyRuntime(o.runtime())
}

const outputGoModule = "module go2rust-output\n"

func goModuleAround(dir string) string { return fileAbove(dir, "go.mod") }

func fileAbove(dir, name string) string {
	for parent := filepath.Dir(dir); parent != dir; dir, parent = parent, filepath.Dir(parent) {
		if _, err := os.Stat(filepath.Join(parent, name)); err == nil {
			return parent
		}
	}
	return ""
}

func leavesGoPackages(outDir, srcDir, around string) error {
	if below, err := filepath.Rel(outDir, withoutLinks(srcDir)); err == nil && filepath.IsLocal(below) {
		return fmt.Errorf("%s holds the Go package in %s; name another output folder", outDir, srcDir)
	}
	goModule := filepath.Join(outDir, "go.mod")
	if text, err := os.ReadFile(goModule); err == nil && string(text) != outputGoModule {
		return fmt.Errorf("%s is a Go module; name another output folder", outDir)
	}
	if around == "" {
		return nil
	}
	build, err := buildFlagsIn(around)
	if err != nil {
		return err
	}
	patterns := []string{"./..."}
	if below, err := filepath.Rel(around, withoutLinks(srcDir)); err == nil && filepath.IsLocal(below) {
		patterns = append(patterns, "./"+filepath.ToSlash(below))
	}
	listed := func(target string, overlay map[string][]byte) (found, wrong map[string]bool, err error) {
		config := loadConfig(packages.NeedName|packages.NeedFiles|packages.NeedEmbedFiles, around, target, build)
		config.Tests, config.Overlay = true, overlay
		pkgs, err := packages.Load(config, patterns...)
		found, wrong = map[string]bool{}, map[string]bool{}
		for _, p := range pkgs {
			found[p.PkgPath] = found[p.PkgPath] || len(p.GoFiles) > 0
			for _, e := range p.Errors {
				wrong[e.Error()] = true
			}
		}
		return found, wrong, err
	}
	return forEach(everyTarget, func(_ int, target string) error {
		before, wrongBefore, err := listed(target, nil)
		if err != nil {
			return nil
		}
		after, wrongAfter, err := listed(target, map[string][]byte{goModule: []byte(outputGoModule)})
		if err != nil {
			return err
		}
		for _, pkgPath := range slices.Sorted(maps.Keys(before)) {
			if before[pkgPath] && !after[pkgPath] {
				return fmt.Errorf("%s holds the Go package %s; name another output folder", outDir, pkgPath)
			}
		}
		for _, message := range slices.Sorted(maps.Keys(wrongAfter)) {
			if !wrongBefore[message] {
				return fmt.Errorf("%s\nGo would say this with a translation in %s; name another output folder", message, outDir)
			}
		}
		return nil
	})
}

func copyRuntime(dir string) error {
	return fs.WalkDir(rt.Source, ".", func(name string, d fs.DirEntry, err error) error {
		if err != nil || d.IsDir() {
			return err
		}
		content, err := rt.Source.ReadFile(name)
		if err != nil {
			return err
		}
		if name == "Cargo.toml" {
			content = withoutTests(content)
		}
		return writeBelow(dir, name, content)
	})
}

func withoutTests(manifest []byte) []byte {
	var kept []byte
	forTests := false
	for line := range bytes.Lines(manifest) {
		if table := bytes.TrimSpace(line); bytes.HasPrefix(table, []byte("[")) {
			forTests = bytes.Equal(table, []byte("[[test]]")) || bytes.HasSuffix(table, []byte("dev-dependencies]"))
		}
		if !forTests {
			kept = append(kept, line...)
		}
	}
	return kept
}

func writeBelow(dir, name string, content []byte) error {
	file := filepath.Join(dir, filepath.FromSlash(name))
	if err := os.MkdirAll(filepath.Dir(file), 0o755); err != nil {
		return err
	}
	return install(file, content)
}

const oneTarget = "autobins = false\nautoexamples = false\nautotests = false\nautobenches = false\n"

func (o *outputTree) finish(targets []string) error {
	if err := trimRuntime(o.top, o.runtime()); err != nil {
		return err
	}
	if err := installCompilerFlags(o.top, o.runtime()); err != nil {
		return err
	}
	if err := os.RemoveAll(filepath.Join(o.runtime(), ".cargo")); err != nil {
		return err
	}
	manifest := filepath.Join(o.top, "Cargo.toml")
	root, err := os.ReadFile(manifest)
	if err != nil && !errors.Is(err, fs.ErrNotExist) {
		return err
	}
	if len(root) > 0 {
		root = append(root, '\n')
	}
	if err := install(manifest, append(root, o.workspace()...)); err != nil {
		return err
	}
	version, err := goOutput(o.module.dir, "env", "GOVERSION")
	if err != nil {
		return err
	}
	for name, content := range map[string][]byte{
		libraryDir + "/gort/go-version": []byte(version + "\n"),
		".gitignore":                    []byte("/target/\n"),
		".gitattributes":                []byte("* -text\n"),
		libraryDir + "/std/LICENSE":     goLicense,
	} {
		if err := writeBelow(o.top, name, content); err != nil {
			return err
		}
	}
	if err := o.finishTests(targets); err != nil {
		return err
	}
	return o.copyLicenses()
}

func (o *outputTree) workspace() string {
	var members, built strings.Builder
	for _, below := range slices.Sorted(maps.Values(o.own)) {
		if below == "" {
			built.WriteString("    \".\",\n")
			continue
		}
		fmt.Fprintf(&members, "    %q,\n", below)
		fmt.Fprintf(&built, "    %q,\n", below)
	}
	if !o.tests.none() {
		fmt.Fprintf(&members, "    %q,\n", testRunnerDir)
		fmt.Fprintf(&built, "    %q,\n", testRunnerDir)
		for _, below := range o.testCrates() {
			fmt.Fprintf(&members, "    %q,\n", below)
		}
	}
	text := "[workspace]\nresolver = \"2\"\nmembers = [\n" + members.String() + "]\ndefault-members = [\n" + built.String() + "]\nexclude = [\"vendor\"]\n"
	if len(o.names) > 0 || !o.tests.none() {
		text += positionsProfile
	}
	return text + profiles
}

var licenseFile = regexp.MustCompile(`(?i)^(licen[cs]e|copying|copyright|notice|patents)([-.].*)?$`)

func (o *outputTree) copyLicenses() error {
	for _, pkgPath := range slices.Sorted(maps.Keys(o.others)) {
		p := o.others[pkgPath]
		if len(p.GoFiles) == 0 {
			continue
		}
		dir, at := filepath.Dir(p.GoFiles[0]), pkgPath
		for {
			entries, err := os.ReadDir(dir)
			if err != nil {
				return err
			}
			for _, entry := range entries {
				if !entry.Type().IsRegular() || !licenseFile.MatchString(entry.Name()) || strings.HasSuffix(entry.Name(), ".go") {
					continue
				}
				content, err := os.ReadFile(filepath.Join(dir, entry.Name()))
				if err != nil {
					return err
				}
				if err := writeBelow(o.top, path.Join("vendor", at, entry.Name()), content); err != nil {
					return err
				}
			}
			if at == p.Module.Path || !within(at, p.Module.Path) {
				break
			}
			dir, at = filepath.Dir(dir), path.Dir(at)
		}
	}
	return nil
}

func (o *outputTree) report(outDir string) {
	count := func(n int, one string) string {
		if n == 1 {
			return "1 " + one
		}
		return fmt.Sprintf("%d %ss", n, one)
	}
	fmt.Printf("Wrote %s of %s to %s; everything they use is in %s.\n", count(len(o.own), "package"), o.module.path, outDir, filepath.Join(outDir, "vendor"))
	for _, pkgPath := range slices.Sorted(maps.Keys(o.built)) {
		fmt.Printf("%s is only for %s, as in Go.\n", pkgPath, strings.Join(o.built[pkgPath], ", "))
	}
	neighbors := map[string]string{}
	for _, p := range o.others {
		if p.Module.Main {
			neighbors[p.Module.Path] = p.Module.Dir
		} else if r := p.Module.Replace; r != nil && r.Version == "" {
			neighbors[p.Module.Path] = r.Path
		}
	}
	for _, name := range sortedPaths(neighbors) {
		fmt.Printf("%s, which comes from the folder %s, is in %s.\n", name, neighbors[name], filepath.Join(outDir, "vendor", filepath.FromSlash(name)))
	}
	if len(o.names) == 1 {
		fmt.Printf("To run it: cd %s && cargo run\n", outDir)
	} else {
		fmt.Printf("To build it: cd %s && cargo build\n", outDir)
	}
	o.reportTests()
}

func (o *outputTree) reportNotBuilt(srcDir string) error {
	if !o.module.whole {
		return nil
	}
	return filepath.WalkDir(srcDir, func(dir string, d fs.DirEntry, err error) error {
		if err != nil {
			return err
		}
		if !d.IsDir() {
			return nil
		}
		name := d.Name()
		if dir != srcDir {
			if strings.HasPrefix(name, ".") || strings.HasPrefix(name, "_") || name == "testdata" || name == "vendor" {
				return fs.SkipDir
			}
			if _, err := os.Stat(filepath.Join(dir, "go.mod")); err == nil {
				return fs.SkipDir
			}
		}
		below, err := filepath.Rel(srcDir, dir)
		if err != nil {
			return err
		}
		pkgPath := path.Join(o.module.path, filepath.ToSlash(below))
		if _, translated := o.own[pkgPath]; translated {
			return nil
		}
		files, err := filepath.Glob(filepath.Join(dir, "*.go"))
		if err != nil || len(files) == 0 {
			return err
		}
		if o.tests.programs[pkgPath] == nil {
			fmt.Fprintf(os.Stderr, "go2rust: not translated: %s, whose build constraints leave out every file on the systems translated for; GOFLAGS=-tags=... adds tags\n", pkgPath)
		}
		return nil
	})
}

func hashOf(content []byte) string { return fmt.Sprintf("%x", sha256.Sum256(content)) }

func readFilesIndex(outDir string) (written map[string][]string, finished bool, err error) {
	b, err := os.ReadFile(filepath.Join(outDir, filesIndex))
	written = map[string][]string{}
	if errors.Is(err, fs.ErrNotExist) {
		return written, true, nil
	}
	if err != nil {
		return nil, false, err
	}
	for line := range strings.Lines(string(b)) {
		if hash, name, ok := strings.Cut(strings.TrimRight(line, "\r\n"), " "); ok {
			written[name] = append(written[name], hash)
		}
	}
	return written, !bytes.HasPrefix(b, []byte(unfinished+"\n")), nil
}

func filesIndexText(written map[string][]string) []byte {
	var b bytes.Buffer
	for _, name := range slices.Sorted(maps.Keys(written)) {
		for _, hash := range slices.Compact(slices.Sorted(slices.Values(written[name]))) {
			fmt.Fprintf(&b, "%s %s\n", hash, name)
		}
	}
	return b.Bytes()
}

func untouched(outDir string) error {
	written, finished, err := readFilesIndex(outDir)
	if err != nil {
		return err
	}
	var edited, missing, foreign []string
	found := map[string]bool{}
	err = filepath.WalkDir(outDir, func(file string, d fs.DirEntry, err error) error {
		if err != nil {
			if file == outDir && errors.Is(err, fs.ErrNotExist) {
				return fs.SkipAll
			}
			return err
		}
		below, err := filepath.Rel(outDir, file)
		if err != nil {
			return err
		}
		name := filepath.ToSlash(below)
		if name == ".git" || name == "target" && len(written) > 0 {
			if d.IsDir() {
				return fs.SkipDir
			}
			return nil
		}
		if d.IsDir() || name == filesIndex || name == "Cargo.lock" && len(written) > 0 || d.Name() == ".DS_Store" {
			return nil
		}
		found[name] = true
		if written[name] == nil {
			foreign = append(foreign, name)
			return nil
		}
		content, err := os.ReadFile(file)
		if err != nil {
			return err
		}
		if !slices.Contains(written[name], hashOf(content)) {
			edited = append(edited, name)
		}
		return nil
	})
	if err != nil {
		return err
	}
	if finished && len(found) > 0 {
		for _, name := range slices.Sorted(maps.Keys(written)) {
			if !found[name] {
				missing = append(missing, name)
			}
		}
	}
	switch {
	case len(edited) > 0:
		return fmt.Errorf("%s holds a translation with changes made since: %s\nTranslate into another folder, or pass -force to write over them", outDir, some(edited))
	case len(missing) > 0:
		return fmt.Errorf("%s holds a translation with files removed since: %s\nTranslate into another folder, or pass -force to write them again", outDir, some(missing))
	case len(foreign) > 0:
		return fmt.Errorf("%s holds files that go2rust did not write: %s\nTranslate into another folder, or pass -force to write among them", outDir, some(foreign))
	}
	return nil
}

func some(names []string) string {
	const shown = 5
	if len(names) <= shown {
		return strings.Join(names, ", ")
	}
	return fmt.Sprintf("%s and %d more", strings.Join(names[:shown], ", "), len(names)-shown)
}

func installTree(from, outDir string) error {
	if err := os.MkdirAll(outDir, 0o755); err != nil {
		return err
	}
	before, _, err := readFilesIndex(outDir)
	if err != nil {
		return err
	}
	contents := map[string][]byte{}
	made := map[string][]string{}
	err = filepath.WalkDir(from, func(file string, d fs.DirEntry, err error) error {
		if err != nil || d.IsDir() || d.Name() == sourcesIndex {
			return err
		}
		below, err := filepath.Rel(from, file)
		if err != nil {
			return err
		}
		name := filepath.ToSlash(below)
		contents[name], err = os.ReadFile(file)
		made[name] = []string{hashOf(contents[name])}
		return err
	})
	if err != nil {
		return err
	}
	either := maps.Clone(made)
	for name, hashes := range before {
		either[name] = slices.Concat(either[name], hashes)
	}
	if err := noLinkedFolders(outDir, either); err != nil {
		return err
	}
	writeIndex := func(text []byte) error {
		index := filepath.Join(from, filesIndex)
		if err := os.WriteFile(index, text, 0o644); err != nil {
			return err
		}
		return os.Rename(index, filepath.Join(outDir, filesIndex))
	}
	if err := writeIndex(slices.Concat([]byte(unfinished+"\n"), filesIndexText(either))); err != nil {
		return err
	}
	for _, name := range slices.Sorted(maps.Keys(contents)) {
		file := filepath.Join(outDir, filepath.FromSlash(name))
		if held, err := os.ReadFile(file); err == nil && bytes.Equal(held, contents[name]) {
			continue
		}
		if err := os.MkdirAll(filepath.Dir(file), 0o755); err != nil {
			return err
		}
		if err := os.Rename(filepath.Join(from, filepath.FromSlash(name)), file); err != nil {
			return err
		}
	}
	for name, hashes := range before {
		if made[name] != nil {
			continue
		}
		file := filepath.Join(outDir, filepath.FromSlash(name))
		content, err := os.ReadFile(file)
		if err != nil || !slices.Contains(hashes, hashOf(content)) {
			continue
		}
		if err := os.Remove(file); err != nil {
			return err
		}
		for dir := filepath.Dir(file); dir != outDir && os.Remove(dir) == nil; dir = filepath.Dir(dir) {
		}
	}
	return writeIndex(filesIndexText(made))
}

func noLinkedFolders(outDir string, names map[string][]string) error {
	seen := map[string]bool{".": true}
	for _, name := range slices.Sorted(maps.Keys(names)) {
		for dir := path.Dir(name); !seen[dir]; dir = path.Dir(dir) {
			seen[dir] = true
			folder := filepath.Join(outDir, filepath.FromSlash(dir))
			if info, err := os.Lstat(folder); err == nil && info.Mode()&fs.ModeSymlink != 0 {
				return fmt.Errorf("%s is a link to another folder; remove it, or translate into another folder", folder)
			}
		}
	}
	return nil
}

type savedCrates struct {
	dir   string
	held  map[string]bool
	mutex sync.Mutex
}

const keptFor = 30 * 24 * time.Hour

func plannedKeys(translators []*translator) map[string][]string {
	targets, keys := map[string][]string{}, map[string][]string{}
	for _, t := range translators {
		for pkgPath, key := range t.planned {
			dir := t.dir(pkgPath)
			targets[dir] = append(targets[dir], t.target)
			keys[dir] = append(keys[dir], key)
		}
	}
	entries := map[string][]string{}
	for dir := range keys {
		entries[dir] = keyEntries(targets[dir], keys[dir])
	}
	return entries
}

func (s *savedCrates) folder(entries []string) string {
	return filepath.Join(s.dir, hashOf([]byte(strings.Join(entries, "\n")))[:32])
}

func (s *savedCrates) restore(translators []*translator) error {
	s.held = map[string]bool{}
	for dir, entries := range plannedKeys(translators) {
		if entries == nil {
			continue
		}
		from := s.folder(entries)
		files, err := os.ReadDir(from)
		if errors.Is(err, fs.ErrNotExist) {
			continue
		}
		if err != nil {
			return err
		}
		for _, file := range files {
			name, err := url.PathUnescape(file.Name())
			if err != nil {
				return err
			}
			content, err := os.ReadFile(filepath.Join(from, file.Name()))
			if err != nil {
				return err
			}
			if err := writeBelow(dir, name, content); err != nil {
				return err
			}
		}
		s.held[dir] = true
		now := time.Now()
		if err := os.Chtimes(from, now, now); err != nil && !errors.Is(err, fs.ErrNotExist) {
			return err
		}
	}
	return nil
}

func (s *savedCrates) keep(translators []*translator) error {
	if err := os.MkdirAll(s.dir, 0o755); err != nil {
		return err
	}
	for dir, entries := range plannedKeys(translators) {
		if entries == nil || s.held[dir] {
			continue
		}
		recorded, index := readSourcesIndex(dir)
		if !slices.Equal(recorded, entries) {
			continue
		}
		work, err := os.MkdirTemp(s.dir, ".saving-*")
		if err != nil {
			return err
		}
		names := append(slices.Collect(maps.Keys(index)), sourcesIndex)
		for _, name := range names {
			content, err := os.ReadFile(filepath.Join(dir, filepath.FromSlash(name)))
			if err == nil {
				err = os.WriteFile(filepath.Join(work, url.PathEscape(name)), content, 0o644)
			}
			if err != nil {
				os.RemoveAll(work)
				return err
			}
		}
		if err := os.Rename(work, s.folder(entries)); err != nil {
			os.RemoveAll(work)
			if _, missing := os.Stat(s.folder(entries)); missing != nil {
				return err
			}
		}
	}
	return s.dropOld()
}

func (s *savedCrates) dropOld() error {
	entries, err := os.ReadDir(s.dir)
	if err != nil {
		return err
	}
	for _, entry := range entries {
		info, err := entry.Info()
		if err != nil || time.Since(info.ModTime()) < keptFor {
			continue
		}
		if err := os.RemoveAll(filepath.Join(s.dir, entry.Name())); err != nil {
			return err
		}
	}
	return nil
}
