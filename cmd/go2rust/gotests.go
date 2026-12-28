package main

import (
	_ "embed"
	"errors"
	"fmt"
	"hash/fnv"
	"io/fs"
	"maps"
	"os"
	"path"
	"path/filepath"
	"slices"
	"strings"
	"sync"

	"golang.org/x/tools/go/packages"

	"go2rust/rules"
)

const (
	testsDir       = libraryDir + "/tests"
	testRunnerDir  = "tests/go"
	testRunnerName = "go_tests"
	testMainFile   = "_testmain.go"
	testingPackage = "testing"
)

//go:embed testrunner/main.rs
var testRunner string

func packageIDFor(pkgPath, tested string) string {
	if tested == "" {
		return pkgPath
	}
	return pkgPath + " [" + tested + ".test]"
}

func isTestMain(p *packages.Package) bool {
	return p.Name == "main" && p.ForTest == "" && strings.HasSuffix(p.ID, ".test") && p.ID == p.PkgPath
}

func isCommand(p *packages.Package) bool { return p.Name == "main" && p.ForTest == "" }

func onlyForTests(p *packages.Package) bool { return p.ForTest != "" || isTestMain(p) }

func testCrateName(p *packages.Package) string {
	return rules.TestCrateName(p.PkgPath, p.ID)
}

func rustFolderPath(p *packages.Package) string {
	outside := p.ForTest != "" && p.PkgPath == p.ForTest+"_test" && !slices.ContainsFunc(p.GoFiles, func(file string) bool { return !strings.HasSuffix(file, "_test.go") })
	if outside {
		return p.ForTest
	}
	return p.PkgPath
}

type testProgram struct {
	crate   string
	targets []string
	broken  map[string]string
}

type goTests struct {
	graphs   [][]*packages.Package
	programs map[string]*testProgram
	folders  map[string]string
	crates   map[string]string
	sources  map[string]string
	mutex    sync.Mutex
}

func (g *goTests) none() bool { return g == nil || len(g.programs) == 0 }

func (g *goTests) program(pkgPath string) *testProgram {
	if g.programs[pkgPath] == nil {
		g.programs[pkgPath] = &testProgram{broken: map[string]string{}}
	}
	return g.programs[pkgPath]
}

func (g *goTests) breaks(pkgPath, target, why string) {
	g.mutex.Lock()
	defer g.mutex.Unlock()
	g.program(pkgPath).broken[target] = why
}

func (t *translator) breaks(pkgPath, why string) {
	t.tree.tests.breaks(pkgPath, t.target, strings.ReplaceAll(why, t.tree.module.dir+string(filepath.Separator), ""))
}

func testsIn(srcDir string, build buildFlags, patterns, targets []string) (*goTests, error) {
	g := &goTests{graphs: make([][]*packages.Package, len(targets)), programs: map[string]*testProgram{}, folders: map[string]string{}, crates: map[string]string{}, sources: map[string]string{}}
	err := forEach(targets, func(i int, target string) error {
		config := loadConfig(packages.NeedName|packages.NeedFiles|packages.NeedImports|packages.NeedDeps|packages.NeedModule|packages.NeedForTest, srcDir, target, build)
		config.Tests = true
		pkgs, err := packages.Load(config, patterns...)
		g.graphs[i] = slices.DeleteFunc(pkgs, func(p *packages.Package) bool { return !onlyForTests(p) })
		return err
	})
	if err != nil {
		return nil, err
	}
	for i, target := range targets {
		for _, p := range g.graphs[i] {
			tested := p.ForTest
			if isTestMain(p) {
				tested = strings.TrimSuffix(p.PkgPath, ".test")
				g.program(tested).crate = testCrateName(p)
			}
			if program := g.program(tested); !slices.Contains(program.targets, target) {
				program.targets = append(program.targets, target)
			}
		}
	}
	return g, nil
}

func (g *goTests) library(i int) []string {
	used := map[string]string{}
	if g != nil {
		packages.Visit(g.graphs[i], translatesImports, func(p *packages.Package) {
			if p.Module == nil && !onlyForTests(p) && len(p.GoFiles) > 0 {
				used[p.PkgPath] = ""
			}
		})
	}
	return sortedPaths(used)
}

func (t *translator) loadTests() ([]*packages.Package, error) {
	config := loadConfig(packages.LoadAllSyntax|packages.NeedModule|packages.NeedEmbedFiles|packages.NeedForTest, t.srcDir, t.target, t.build)
	config.Tests = true
	config.ParseFile = t.swapped.parsing(&t.parsed)
	pkgs, err := packages.Load(config, t.patterns...)
	if err != nil {
		return nil, err
	}
	t.swapped.list(pkgs)
	giveOwnSyntax(pkgs)
	broken := map[string][]string{}
	var mains []*packages.Package
	for _, p := range pkgs {
		if !onlyForTests(p) {
			continue
		}
		tested := p.ForTest
		if isTestMain(p) {
			tested = strings.TrimSuffix(p.PkgPath, ".test")
			mains = append(mains, p)
		}
		packages.Visit([]*packages.Package{p}, nil, func(q *packages.Package) {
			for _, err := range q.Errors {
				if text := strings.TrimPrefix(err.Error(), "-: "); !slices.Contains(broken[tested], text) {
					broken[tested] = append(broken[tested], text)
				}
			}
		})
	}
	for tested, errs := range broken {
		t.breaks(tested, strings.Join(errs, "\n"))
	}
	mains = slices.DeleteFunc(mains, func(p *packages.Package) bool {
		return broken[strings.TrimSuffix(p.PkgPath, ".test")] != nil
	})
	mains = slices.DeleteFunc(mains, func(p *packages.Package) bool {
		err := importLinked([]*packages.Package{p})
		if err != nil {
			t.breaks(strings.TrimSuffix(p.PkgPath, ".test"), err.Error())
		}
		return err != nil
	})
	maps.Copy(t.pushed, pushedLinknames(mains))
	packages.Visit(mains, nil, func(p *packages.Package) { t.infos[p.Types] = p.TypesInfo })
	return slices.DeleteFunc(mains, func(p *packages.Package) bool {
		missing, err := t.missingFromTheRuntime([]*packages.Package{p})
		if err != nil {
			t.breaks(strings.TrimSuffix(p.PkgPath, ".test"), err.Error())
		}
		maps.Copy(t.unwritten, missing)
		return err != nil
	}), nil
}

func (t *translator) translateTests() error {
	mains, err := t.loadTests()
	if err != nil {
		return err
	}
	for _, p := range mains {
		if err := t.translateTest(p); err != nil {
			t.breaks(strings.TrimSuffix(p.PkgPath, ".test"), err.Error())
		}
	}
	return nil
}

func (t *translator) translateTest(p *packages.Package) (err error) {
	defer func() {
		if r := recover(); r != nil {
			err = fmt.Errorf("go2rust: %v", r)
		}
	}()
	_, err = t.translate(p, "")
	return err
}

func rootsLast(a, b, root string) int {
	switch root {
	case a:
		return 1
	case b:
		return -1
	default:
		return 0
	}
}

func keepOwnCopies(root string, filePaths map[string]string, own map[string]bool) string {
	for module := range own {
		root = strings.Replace(root, fmt.Sprintf("#[path = %q]\nmod %s;", filePaths[module], module), fmt.Sprintf("mod %s;", module), 1)
		root = strings.Replace(root, fmt.Sprintf("%q of %q", module+".lines", filePaths[module]), fmt.Sprintf("%q", module+".lines"), 1)
	}
	return root
}

func (o *outputTree) testsFolder() string {
	if o == nil {
		return ""
	}
	return filepath.Join(o.top, filepath.FromSlash(testsDir))
}

func (o *outputTree) placeTests() {
	for _, graph := range o.tests.graphs {
		packages.Visit(graph, nil, func(p *packages.Package) {
			if onlyForTests(p) {
				o.tests.crates[p.ID] = filepath.Join(o.testsFolder(), testCrateName(p))
				o.tests.sources[p.ID] = o.rustFolder(p)
			}
		})
	}
}

func (t *translator) sourceDir(id, crate string) string {
	if t.tree != nil && t.tree.tests != nil && t.tree.tests.sources[id] != "" {
		return t.tree.tests.sources[id]
	}
	return crate
}

func (o *outputTree) rustFolder(p *packages.Package) string {
	tested := rustFolderPath(p)
	if below, ok := o.tests.folders[tested]; ok {
		return filepath.Join(o.top, filepath.FromSlash(below))
	}
	if dir, ok := o.dirs[tested]; ok {
		return dir
	}
	return o.tests.crates[p.ID]
}

func (o *outputTree) testsByRunner(dir string) bool {
	return o != nil && !o.tests.none() && !o.vendors(dir)
}

func (o *outputTree) finishTests(all []string) error {
	if o.tests.none() {
		return nil
	}
	below := maps.Clone(o.own)
	maps.Copy(below, o.tests.folders)
	var list strings.Builder
	for _, pkgPath := range slices.Sorted(maps.Keys(below)) {
		program := o.tests.programs[pkgPath]
		if program == nil {
			writeTestedPackage(&list, pkgPath, below[pkgPath], "Tests::None", o.targetsOf(pkgPath, all), all)
			continue
		}
		var works []string
		failing := map[string][]string{}
		for _, target := range program.targets {
			if why, broken := program.broken[target]; broken {
				failing[why] = append(failing[why], target)
			} else {
				works = append(works, target)
			}
		}
		if len(works) > 0 {
			writeTestedPackage(&list, pkgPath, below[pkgPath], fmt.Sprintf("Tests::Program(%q)", program.crate), works, all)
		}
		for _, why := range slices.Sorted(maps.Keys(failing)) {
			writeTestedPackage(&list, pkgPath, below[pkgPath], fmt.Sprintf("Tests::NotTranslated(%s)", rustString(why)), failing[why], all)
		}
		untested := slices.DeleteFunc(slices.Clone(o.targetsOf(pkgPath, all)), func(target string) bool { return slices.Contains(program.targets, target) })
		if len(untested) > 0 {
			writeTestedPackage(&list, pkgPath, below[pkgPath], "Tests::None", untested, all)
		}
	}
	if err := o.copyTestdata(below); err != nil {
		return err
	}
	leftOut, err := o.leftOut(below)
	if err != nil {
		return err
	}
	files := map[string]string{
		"left_out.txt": leftOut,
		"main.rs":      testRunner,
		"packages.rs":  "use super::{Package, Tests};\n\npub const PACKAGES: &[Package] = &[\n" + list.String() + "];\n",
		"Cargo.toml":   fmt.Sprintf("[package]\nname = %q\nversion = \"0.1.0\"\nedition = \"2021\"\n%s\n[[test]]\nname = %q\npath = \"main.rs\"\nharness = false\n", testRunnerName, oneTarget, testRunnerName),
	}
	for name, text := range files {
		if err := writeBelow(o.top, path.Join(testRunnerDir, name), []byte(text)); err != nil {
			return err
		}
	}
	return nil
}

func writtenByGo2rust(dir string) bool {
	_, err := os.Stat(filepath.Join(dir, filesIndex))
	return err == nil || strings.HasPrefix(filepath.Base(dir), ".go2rust-")
}

func (o *outputTree) leftOut(folders map[string]string) (string, error) {
	sources := map[string]string{"": o.module.dir}
	if !o.module.whole {
		sources = map[string]string{}
		for pkgPath, below := range folders {
			sources[below] = filepath.Join(o.module.dir, filepath.FromSlash(o.module.below(pkgPath)))
		}
	}
	found := map[string]bool{}
	add := func(kind, name string) {
		h := fnv.New64a()
		h.Write([]byte(kind + " " + name))
		found[fmt.Sprintf("%016x\n", h.Sum64())] = true
	}
	for below, source := range sources {
		err := filepath.WalkDir(source, func(file string, d fs.DirEntry, err error) error {
			if err != nil {
				return err
			}
			if d.IsDir() {
				if d.Name() == ".git" || writtenByGo2rust(file) {
					return fs.SkipDir
				}
				return nil
			}
			rel, err := filepath.Rel(source, file)
			if err != nil {
				return err
			}
			name := path.Join(below, filepath.ToSlash(rel))
			if _, err := os.Stat(filepath.Join(o.top, filepath.FromSlash(name))); errors.Is(err, fs.ErrNotExist) {
				add("file", name)
				add("folder", path.Dir(name))
			}
			return nil
		})
		if err != nil {
			return "", err
		}
	}
	return strings.Join(slices.Sorted(maps.Keys(found)), ""), nil
}

func (o *outputTree) targetsOf(pkgPath string, all []string) []string {
	if _, own := o.own[pkgPath]; !own {
		return nil
	}
	if some, limited := o.built[pkgPath]; limited {
		return some
	}
	return all
}

func writeTestedPackage(list *strings.Builder, pkgPath, folder, tests string, on, all []string) {
	if len(on) == 0 {
		return
	}
	if cfg := cfgFor(on, all); cfg != "" {
		fmt.Fprintf(list, "    #[cfg(%s)]\n", cfg)
	}
	fmt.Fprintf(list, "    Package { path: %s, folder: %s, tests: %s },\n", rustString(pkgPath), rustString(folder), tests)
}

func rustString(text string) string {
	var quoted strings.Builder
	quoted.WriteByte('"')
	for _, r := range text {
		switch {
		case r == '"' || r == '\\':
			quoted.WriteString("\\" + string(r))
		case r == '\n':
			quoted.WriteString("\\n")
		case r < ' ' || r == 0x7f:
			fmt.Fprintf(&quoted, "\\u{%x}", r)
		default:
			quoted.WriteRune(r)
		}
	}
	quoted.WriteByte('"')
	return quoted.String()
}

func (o *outputTree) testCrates() []string {
	var crates []string
	if !o.tests.none() {
		for _, program := range o.tests.programs {
			if program.crate != "" && len(program.broken) < len(program.targets) {
				crates = append(crates, testsDir+"/"+program.crate)
			}
		}
	}
	slices.Sort(crates)
	return crates
}

func (o *outputTree) copyTestdata(folders map[string]string) error {
	copyFrom := func(source, below string) error {
		return filepath.WalkDir(source, func(file string, d fs.DirEntry, err error) error {
			if err != nil {
				return err
			}
			if d.IsDir() {
				return nil
			}
			info, err := os.Stat(file)
			if err != nil || !info.Mode().IsRegular() {
				fmt.Fprintf(os.Stderr, "%s is not a file, so it is not copied and a test that reads it won't find it\n", file)
				return nil
			}
			content, err := os.ReadFile(file)
			if err != nil {
				return err
			}
			rel, err := filepath.Rel(source, file)
			if err != nil {
				return err
			}
			return writeBelow(o.top, path.Join(below, filepath.ToSlash(rel)), content)
		})
	}
	if !o.module.whole {
		for pkgPath, below := range folders {
			source := filepath.Join(o.module.dir, filepath.FromSlash(o.module.below(pkgPath)), "testdata")
			if err := copyFrom(source, path.Join(below, "testdata")); err != nil && !errors.Is(err, fs.ErrNotExist) {
				return err
			}
		}
		return nil
	}
	return filepath.WalkDir(o.module.dir, func(dir string, d fs.DirEntry, err error) error {
		if err != nil || !d.IsDir() {
			return err
		}
		below, err := filepath.Rel(o.module.dir, dir)
		if err != nil {
			return err
		}
		if d.Name() == "testdata" {
			if err := copyFrom(dir, filepath.ToSlash(below)); err != nil {
				return err
			}
			return fs.SkipDir
		}
		if below != "." {
			if _, err := os.Stat(filepath.Join(dir, "go.mod")); err == nil || strings.HasPrefix(d.Name(), ".") || d.Name() == "vendor" {
				return fs.SkipDir
			}
		}
		return nil
	})
}

func (o *outputTree) reportTests() {
	if o.tests.none() {
		return
	}
	fmt.Println("To run its Go tests: cargo test")
	for _, pkgPath := range slices.Sorted(maps.Keys(o.tests.programs)) {
		broken := slices.Sorted(maps.Values(o.tests.programs[pkgPath].broken))
		if why := slices.Compact(broken); len(why) > 0 {
			fmt.Fprintf(os.Stderr, "go2rust: the tests of %s were not translated, so cargo test will say they failed:\n%s\n", pkgPath, strings.Join(why, "\n"))
		}
	}
}
