package main

import (
	"cmp"
	"crypto/sha256"
	"errors"
	"fmt"
	"go/ast"
	"go/token"
	"go/types"
	"maps"
	"os"
	"path/filepath"
	"regexp"
	"slices"
	"sort"
	"strings"
	"sync"

	"golang.org/x/tools/go/packages"

	"go2rust/cmd/go2rust/ports"
)

var everyTarget = ports.All()

var rustNames = map[string]string{
	"darwin":  `target_os = "macos"`,
	"linux":   `target_os = "linux"`,
	"windows": `target_os = "windows"`,
	"amd64":   `target_arch = "x86_64"`,
	"arm64":   `target_arch = "aarch64"`,
}

type crate struct {
	name         string
	rootFile     string
	files        map[string]rustFile
	filePaths    map[string]string
	fset         *token.FileSet
	funcs        *goFuncs
	literalDepth int
	deps         map[string]string
	shapes       map[string]string
	native       string
	manifest     string
	key          string
}

type rustFile struct {
	text   string
	goFile string
}

func checkTargets(targets []string) error {
	for i, target := range targets {
		if !slices.Contains(everyTarget, target) {
			return fmt.Errorf("the runtime does not run on %q: -targets takes %s", target, strings.Join(everyTarget, ", "))
		}
		if slices.Contains(targets[:i], target) {
			return fmt.Errorf("-targets names %s twice", target)
		}
	}
	return nil
}

func cacheFor(dir string, targets []string, build buildFlags) string {
	name := goVersion()
	if len(targets) < len(everyTarget) {
		sorted := slices.Sorted(slices.Values(targets))
		name += "-" + strings.ReplaceAll(strings.Join(sorted, "-"), "/", "_")
	}
	if len(build.tags) > len(translationTags) {
		name += fmt.Sprintf("-tags_%.6x", sha256.Sum256([]byte(strings.Join(build.tags, ","))))
	}
	return filepath.Join(dir, name)
}

const atOnce = 2

func forEach(targets []string, do func(i int, target string) error) error {
	errs := make([]error, len(targets))
	running := make(chan struct{}, atOnce)
	var wg sync.WaitGroup
	for i, target := range targets {
		wg.Add(1)
		go func() {
			defer wg.Done()
			running <- struct{}{}
			errs[i] = do(i, target)
			<-running
		}()
	}
	wg.Wait()
	return errors.Join(errs...)
}

func goEnvironment(target string, build buildFlags) []string {
	goos, goarch, _ := strings.Cut(target, "/")
	return append(os.Environ(), "CGO_ENABLED=0", "GOFLAGS="+build.String(), "GOOS="+goos, "GOARCH="+goarch)
}

func load(mode packages.LoadMode, srcDir, target string, build buildFlags, swapped swappedFiles, paths []string, parsed *sync.Map) ([]*packages.Package, error) {
	config := loadConfig(mode, srcDir, target, build)
	config.ParseFile = swapped.parsing(parsed)
	pkgs, err := packages.Load(config, paths...)
	packages.Visit(pkgs, nil, func(p *packages.Package) {
		if p.Module == nil || p.Module.GoVersion != "" || p.TypesInfo == nil {
			return
		}
		for file := range p.TypesInfo.FileVersions {
			if file.GoVersion == "" {
				p.TypesInfo.FileVersions[file] = languageOf(p)
			}
		}
	})
	swapped.list(pkgs)
	return pkgs, err
}

const languageWithoutAGoLine = "go1.16"

func languageOf(p *packages.Package) string {
	switch {
	case p.Module == nil:
		return ""
	case p.Module.GoVersion == "":
		return languageWithoutAGoLine
	default:
		return "go" + p.Module.GoVersion
	}
}

func checkCommands(pkgs []*packages.Package) error {
	var errs []error
	packages.Visit(pkgs, nil, func(p *packages.Package) {
		if !isCommand(p) || p.Types == nil {
			return
		}
		config := types.Config{Sizes: p.TypesSizes, Importer: importerOf(p), GoVersion: languageOf(p)}
		info := &types.Info{
			Types:        map[ast.Expr]types.TypeAndValue{},
			Defs:         map[*ast.Ident]types.Object{},
			Uses:         map[*ast.Ident]types.Object{},
			Implicits:    map[ast.Node]types.Object{},
			Instances:    map[*ast.Ident]types.Instance{},
			Scopes:       map[ast.Node]*types.Scope{},
			Selections:   map[*ast.SelectorExpr]*types.Selection{},
			FileVersions: map[*ast.File]string{},
		}
		checked, err := config.Check("main", p.Fset, p.Syntax, info)
		if err != nil {
			errs = append(errs, err)
			return
		}
		p.Types, p.TypesInfo = checked, info
	})
	return errors.Join(errs...)
}

type importing func(path string) (*types.Package, error)

func (f importing) Import(path string) (*types.Package, error) { return f(path) }

func importerOf(p *packages.Package) types.Importer {
	return importing(func(path string) (*types.Package, error) {
		if path == "unsafe" {
			return types.Unsafe, nil
		}
		imported := p.Imports[path]
		if imported == nil || imported.Types == nil {
			return nil, fmt.Errorf("%s imports %s, which was not loaded", p.PkgPath, path)
		}
		return imported.Types, nil
	})
}

func (s swappedFiles) parsing(parsed *sync.Map) func(fset *token.FileSet, filename string, src []byte) (*ast.File, error) {
	return func(fset *token.FileSet, filename string, src []byte) (*ast.File, error) {
		return s.parse(fset, filename, src, parsed)
	}
}

func loadConfig(mode packages.LoadMode, dir, target string, build buildFlags) *packages.Config {
	return &packages.Config{
		Mode:       mode,
		Dir:        dir,
		Env:        goEnvironment(target, buildFlags{}),
		BuildFlags: build.arguments(),
	}
}

type targetGraph struct {
	target          string
	build           buildFlags
	extra           []string
	roots           []*packages.Package
	plainGo         []string
	swapped         swappedFiles
	otherProcessors []string
}

func sharedPackages(srcDir, rt string, build buildFlags, wanted, targets []string, tests *goTests, allowPlainGo bool) ([]targetGraph, error) {
	graphs := make([]targetGraph, len(targets))
	built := make([]map[string]bool, len(targets))
	absent := make([]map[string]bool, len(targets))
	forTests := make([]map[string]bool, len(targets))
	for i := range targets {
		forTests[i] = map[string]bool{}
		for _, path := range tests.library(i) {
			forTests[i][path] = true
		}
	}
	for {
		err := forEach(targets, func(i int, target string) error {
			g := &graphs[i]
			if built[i] != nil && len(g.extra) == 0 {
				return nil
			}
			graph := func() ([]*packages.Package, error) {
				return load(packages.NeedName|packages.NeedFiles|packages.NeedImports|packages.NeedDeps|packages.NeedModule|packages.NeedEmbedFiles, srcDir, target, g.build, g.swapped, slices.Concat(wanted, g.extra), &sync.Map{})
			}
			first := built[i] == nil
			if first {
				g.target, g.build = target, build
			}
			pkgs, err := graph()
			if err != nil {
				return err
			}
			if first {
				if err := compileErrors(pkgs, target); err != nil {
					return err
				}
			}
			if first && allowPlainGo {
				lacking, err := functionsLackingABody(pkgs, rt)
				if err != nil {
					return err
				}
				if len(lacking) > 0 {
					g.build = build.with(plainGo)
					plain, err := graph()
					if err != nil {
						return err
					}
					others := withOtherFiles(pkgs, plain)
					if slices.ContainsFunc(slices.Collect(maps.Keys(lacking)), func(p *packages.Package) bool { return slices.Contains(others, p.PkgPath) }) {
						g.plainGo, pkgs = others, plain
					} else {
						g.build = build
					}
					if err := g.useOtherProcessorsFiles(pkgs, rt, target); err != nil {
						return err
					}
				}
			}
			g.roots = pkgs
			built[i] = map[string]bool{}
			packages.Visit(pkgs, translatesImports, func(p *packages.Package) {
				if p.Module == nil && len(p.GoFiles) > 0 && p.Name != "main" {
					built[i][p.PkgPath] = true
				}
			})
			return nil
		})
		if err != nil {
			return nil, err
		}
		again := false
		for i := range targets {
			if absent[i] == nil {
				absent[i] = map[string]bool{}
			}
			for _, path := range graphs[i].extra {
				absent[i][path] = !built[i][path]
			}
			graphs[i].extra = slices.DeleteFunc(graphs[i].extra, func(path string) bool { return absent[i][path] })
		}
		for i := range targets {
			for _, other := range slices.Concat(built, forTests) {
				for path := range other {
					if !built[i][path] && !absent[i][path] && !slices.Contains(graphs[i].extra, path) {
						graphs[i].extra = append(graphs[i].extra, path)
						again = true
					}
				}
			}
			sort.Strings(graphs[i].extra)
		}
		if !again {
			return graphs, nil
		}
	}
}

func (g *targetGraph) useOtherProcessorsFiles(pkgs []*packages.Package, rt, target string) error {
	lacking, err := functionsLackingABody(pkgs, rt)
	if err != nil {
		return err
	}
	g.swapped = swappedFiles{}
	for p, functions := range lacking {
		swapped, err := filesForAnotherProcessor(p, target, g.build.tags, functions)
		if err != nil {
			return err
		}
		if swapped != nil {
			maps.Copy(g.swapped, swapped)
			g.otherProcessors = append(g.otherProcessors, p.PkgPath)
		}
	}
	sort.Strings(g.otherProcessors)
	g.swapped.list(pkgs)
	return nil
}

func (t *translator) ownFiles(pkgs []*packages.Package) {
	t.translated, t.excluded = map[string]bool{}, map[string]bool{}
	packages.Visit(pkgs, func(p *packages.Package) bool {
		if p.Module != nil && p.Module.Main {
			for _, f := range p.CompiledGoFiles {
				t.translated[f] = true
			}
			for _, f := range p.IgnoredFiles {
				if strings.HasSuffix(f, ".go") && !strings.HasSuffix(f, "_test.go") {
					t.excluded[f] = true
				}
			}
		}
		return true
	}, nil)
}

func reportUncovered(translators []*translator, tags []string) {
	uncovered := map[string]string{}
	for _, t := range translators {
		for f := range t.excluded {
			uncovered[f] = ""
		}
	}
	var targets []string
	for _, t := range translators {
		builtAs := t.target
		if len(t.plainGo) > 0 {
			builtAs += " with the tag " + plainGo
		}
		targets = append(targets, builtAs)
		for f := range t.translated {
			delete(uncovered, f)
		}
	}
	for _, f := range sortedPaths(uncovered) {
		fmt.Fprintf(os.Stderr, "go2rust: not translated: %s, which Go does not build for %s with the build tags %s; GOFLAGS=-tags=... adds tags\n", f, strings.Join(targets, ", "), strings.Join(tags, ", "))
	}
}

func writeCrates(translators []*translator, formatter formatterProgram) error {
	dirs := map[string]string{}
	// A crate that is found current later is so with the shapes' crates it
	// takes, so those are written first.
	written := map[string]int{}
	for _, t := range translators {
		for dir, c := range t.crates {
			dirs[dir] = ""
			switch {
			case len(c.filePaths) > 0:
				written[dir] = 2
			case c.native == "":
				written[dir] = 1
			}
		}
	}
	var all []string
	for _, t := range translators {
		all = append(all, t.target)
	}
	taken := reservedCrateNames()
	for _, t := range translators {
		for _, dir := range t.done {
			if c := t.crates[dir]; c == nil || c.rootFile != "main.rs" {
				taken[filepath.Base(dir)] = true
			}
		}
	}
	for _, t := range translators {
		for dir, c := range t.crates {
			if c.rootFile == "main.rs" && t.tree == nil {
				c.name = freeName(crateIdent(filepath.Base(dir)), taken)
			}
		}
	}
	order := sortedPaths(dirs)
	slices.SortStableFunc(order, func(a, b string) int { return cmp.Compare(written[a], written[b]) })
	for _, dir := range order {
		var versions []*crate
		var targets, keys []string
		for _, t := range translators {
			if c, ok := t.crates[dir]; ok {
				versions = append(versions, c)
				targets = append(targets, t.target)
				keys = append(keys, c.key)
			}
		}
		if err := translators[0].writeCrate(dir, versions, targets, all, formatter, keyEntries(targets, keys)); err != nil {
			return err
		}
	}
	return nil
}

func (t *translator) writeCrate(dir string, versions []*crate, targets, all []string, formatter formatterProgram, keys []string) error {
	first := versions[0]
	if first.native != "" {
		for i, c := range versions {
			if c.native != first.native || c.manifest != first.manifest {
				return fmt.Errorf("the crate %s has one text for %s and another for %s", first.name, targets[0], targets[i])
			}
		}
		if err := writeIfChanged(filepath.Join(dir, "lib.rs"), onlyFor(all, first.name, first.native)); err != nil {
			return err
		}
		return writeIfChanged(filepath.Join(dir, "Cargo.toml"), first.manifest)
	}
	goFiles := map[string]string{}
	depth := 0
	for _, c := range versions {
		depth = max(depth, c.literalDepth)
		for name, f := range c.files {
			goFiles[name] = f.goFile
		}
	}
	shapes := map[string]string{}
	for _, c := range versions {
		for file, text := range c.shapes {
			shapes[t.rel(dir, file)] = text
		}
	}
	files := map[string]string{}
	lines := map[string]*fileLines{}
	for _, name := range sortedPaths(goFiles) {
		lines[name] = &fileLines{goFile: goFiles[name]}
		var texts, having []string
		for i, c := range versions {
			f, ok := c.files[name]
			if !ok {
				continue
			}
			texts = append(texts, lineMarks(f.text, c.fset, c.funcs, lines[name]))
			having = append(having, targets[i])
		}
		if name == "main.rs" && t.tree != nil {
			for _, target := range all {
				if !slices.Contains(targets, target) {
					texts, having = append(texts, notBuiltHere(texts[0], first.name)), append(having, target)
				}
			}
		}
		split := items
		if name == first.rootFile {
			split = rootItemsOf(texts)
		}
		files[name] = mergeTexts(texts, having, split)
	}
	built := all
	if t.tree != nil {
		built = targets
	}
	if depth > deepLiterals {
		files[first.rootFile] = fmt.Sprintf("#![recursion_limit = \"%d\"]\n", 128+4*depth) + files[first.rootFile]
	}
	if first.rootFile == "lib.rs" {
		files["lib.rs"] = onlyFor(built, first.name, files["lib.rs"])
	}
	if first.rootFile == "main.rs" && t.tree == nil {
		if err := installCompilerFlags(dir, t.rt); err != nil {
			return err
		}
	}
	read := targets
	if t.tree != nil {
		read = all
	}
	return writeRust(dir, first.name, first.rootFile, files, first.filePathsIn(versions), lines, t.manifest(dir, versions, targets, read), shapes, formatter, keys)
}

func (c *crate) filePathsIn(versions []*crate) map[string]string {
	all := map[string]string{}
	for _, version := range versions {
		maps.Copy(all, version.filePaths)
	}
	return all
}

func notBuiltHere(text, command string) string {
	var header strings.Builder
	parts := items(text)
	last := -1
	for i, part := range parts {
		if strings.Contains("\n"+part, "\n#![") || strings.Contains("\n"+part, "\n//!") {
			last = i
		}
	}
	for _, part := range parts[:last+1] {
		header.WriteString(part)
	}
	return fmt.Sprintf("%s\nfn main() {\n    eprintln!(%q);\n    std::process::exit(1);\n}\n", header.String(), command+": Go does not build this command for this system")
}

func items(text string) []string {
	var out []string
	attributesOnly, open, depth := true, false, 0
	lines := strings.SplitAfter(text, "\n")
	for i, end := range lineEnds(text) {
		if !open {
			out = append(out, "")
			attributesOnly, open = true, true
		}
		out[len(out)-1] += lines[i]
		depth = end.depth
		code := strings.TrimSpace(end.code)
		if code != "" && !strings.HasPrefix(code, "#[") {
			attributesOnly = false
		}
		if attributesOnly && strings.TrimSpace(lines[i]) == "" {
			open = false
			continue
		}
		open = depth > 0 || attributesOnly || !strings.HasSuffix(code, "}") && !strings.HasSuffix(code, ";") && !strings.HasSuffix(code, "]")
	}
	return out
}

func hasCode(text string) bool {
	return slices.ContainsFunc(lineEnds(text), func(end lineEnd) bool { return strings.TrimSpace(end.code) != "" })
}

type lineEnd struct {
	depth int
	code  string
}

func lineEnds(text string) []lineEnd {
	var ends []lineEnd
	depth := 0
	var code strings.Builder
	for i := 0; i < len(text); {
		rest := text[i:]
		n := 1
		switch c := rest[0]; {
		case c == '\n':
			ends = append(ends, lineEnd{depth, code.String()})
			code.Reset()
			i++
			continue
		case strings.HasPrefix(rest, "//"):
			n = strings.IndexByte(rest, '\n')
			if n < 0 {
				n = len(rest)
			}
			i += n
			continue
		case strings.HasPrefix(rest, "/*"):
			i += strings.Index(rest, "*/") + 2
			continue
		default:
			if token := rustLiteral.FindString(rest); token != "" {
				n = len(token)
				for range strings.Count(token, "\n") {
					ends = append(ends, lineEnd{depth + 1, code.String()})
				}
			} else if strings.IndexByte("{([", c) >= 0 {
				depth++
			} else if strings.IndexByte("})]", c) >= 0 {
				depth--
			}
		}
		code.WriteString(rest[:n])
		i += n
	}
	return append(ends, lineEnd{depth, code.String()})
}

var rustLiteral = regexp.MustCompile(`^(?:[A-Za-z_][A-Za-z0-9_]*|"(?:[^"\\]|\\(?s:.))*"|'(?:[^'\\]|\\(?:x[0-9a-fA-F]{2}|u\{[0-9a-fA-F]+\}|.))'|'[A-Za-z_][A-Za-z0-9_]*)`)

func rootItemsOf(texts []string) func(string) []string {
	ends := map[string]string{"gort::type_links![": "];", "gort::type_lists![": "];", "gort::line_tables![": "];", "    DONE.call_once(|| {": "    });"}
	maps.DeleteFunc(ends, func(start, _ string) bool {
		return slices.ContainsFunc(texts, func(text string) bool { return !strings.Contains(text, "\n"+start+"\n") })
	})
	return func(text string) []string { return rootItems(text, ends) }
}

func rootItems(text string, ends map[string]string) []string {
	var out []string
	for _, item := range items(text) {
		end := ""
		out = append(out, "")
		for _, line := range strings.SplitAfter(item, "\n") {
			if bare := strings.TrimSuffix(line, "\n"); end != "" && bare == end {
				end = ""
				out = append(out, "")
			} else if end != "" {
				out = append(out, "")
			} else if ends[bare] != "" {
				end = ends[bare]
			}
			out[len(out)-1] += line
		}
	}
	return out
}

type mergedItem struct {
	text string
	on   []string
}

func mergeTexts(texts, targets []string, split func(string) []string) string {
	if len(slices.Compact(slices.Clone(texts))) == 1 {
		return texts[0]
	}
	var merged []mergedItem
	for i, text := range texts {
		merged = alignItems(merged, split(text), targets[i])
	}
	var b strings.Builder
	for _, item := range merged {
		if cfg := cfgFor(item.on, targets); cfg != "" && hasCode(item.text) {
			fmt.Fprintf(&b, "#[cfg(%s)]\n", cfg)
		}
		b.WriteString(item.text)
	}
	return b.String()
}

func alignItems(merged []mergedItem, version []string, target string) []mergedItem {
	start := 0
	for start < len(merged) && start < len(version) && merged[start].text == version[start] {
		start++
	}
	oldEnd, newEnd := len(merged), len(version)
	for oldEnd > start && newEnd > start && merged[oldEnd-1].text == version[newEnd-1] {
		oldEnd--
		newEnd--
	}
	rows, columns := oldEnd-start, newEnd-start
	common := make([][]int, rows+1)
	for i := range common {
		common[i] = make([]int, columns+1)
	}
	for i := rows - 1; i >= 0; i-- {
		for j := columns - 1; j >= 0; j-- {
			if merged[start+i].text == version[start+j] {
				common[i][j] = common[i+1][j+1] + 1
			} else {
				common[i][j] = max(common[i+1][j], common[i][j+1])
			}
		}
	}
	shared := func(item mergedItem) mergedItem {
		return mergedItem{item.text, append(slices.Clone(item.on), target)}
	}
	var out []mergedItem
	for _, item := range merged[:start] {
		out = append(out, shared(item))
	}
	i, j := 0, 0
	for i < rows || j < columns {
		switch {
		case i < rows && j < columns && merged[start+i].text == version[start+j]:
			out = append(out, shared(merged[start+i]))
			i++
			j++
		case j == columns || i < rows && common[i+1][j] >= common[i][j+1]:
			out = append(out, merged[start+i])
			i++
		default:
			out = append(out, mergedItem{version[start+j], []string{target}})
			j++
		}
	}
	for _, item := range merged[oldEnd:] {
		out = append(out, shared(item))
	}
	return out
}

func cfgFor(on, targets []string) string {
	if len(on) == len(targets) {
		return ""
	}
	var clauses []string
	covered := map[string]bool{}
	for part := range 2 {
		groups := map[string][]string{}
		for _, target := range targets {
			name := strings.Split(target, "/")[part]
			groups[name] = append(groups[name], target)
		}
		names := make([]string, 0, len(groups))
		for name := range groups {
			names = append(names, name)
		}
		sort.Strings(names)
		for _, name := range names {
			group := groups[name]
			whole, news := true, false
			for _, target := range group {
				whole = whole && slices.Contains(on, target)
				news = news || !covered[target]
			}
			if whole && news {
				clauses = append(clauses, rustNames[name])
				for _, target := range group {
					covered[target] = true
				}
			}
		}
	}
	for _, target := range on {
		if !covered[target] {
			goos, goarch, _ := strings.Cut(target, "/")
			clauses = append(clauses, fmt.Sprintf("all(%s, %s)", rustNames[goos], rustNames[goarch]))
		}
	}
	if len(clauses) == 1 {
		return clauses[0]
	}
	return "any(" + strings.Join(clauses, ", ") + ")"
}
