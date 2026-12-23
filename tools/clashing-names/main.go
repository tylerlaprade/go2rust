package main

import (
	"errors"
	"flag"
	"fmt"
	"go/ast"
	"go/parser"
	"go/scanner"
	"go/token"
	"io/fs"
	"maps"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"runtime"
	"slices"
	"strings"

	"go2rust/rules"
)

const readable = "cmd/go2rust-rules/testdata/readable"

var declarations = map[string]func(names []string, types []receiver) string{
	"constants": eachNamed("const %s = 1\n"),
	"functions": eachNamed("func %s() {}\n"),
	"types":     eachNamed("type %s struct{}\n"),
	"variables": eachNamed("var %s = 1\n"),
	"methods":   asMethods,
	"fields":    asFields,
}

var localsCanHide = map[string]bool{"constants": true, "functions": true, "types": true, "variables": true}

type receiver struct {
	name       string
	parameters int
}

func (r receiver) String() string {
	if r.parameters == 0 {
		return r.name
	}
	return r.name + "[" + strings.TrimSuffix(strings.Repeat("_, ", r.parameters), ", ") + "]"
}

func eachNamed(declaration string) func([]string, []receiver) string {
	return func(names []string, _ []receiver) string {
		var b strings.Builder
		for _, name := range names {
			fmt.Fprintf(&b, declaration, name)
		}
		return b.String()
	}
}

func asMethods(names []string, types []receiver) string {
	var b strings.Builder
	b.WriteString("type clashing_methods int\n\n")
	for _, typ := range append(types, receiver{name: "clashing_methods"}) {
		for _, name := range names {
			fmt.Fprintf(&b, "func (%s) %s() {}\n", typ, name)
		}
	}
	b.WriteString("\nfunc init() {\n\tvalue := clashing_methods(1)\n\tpointer := &value\n")
	for _, name := range names {
		fmt.Fprintf(&b, "\tvalue.%s()\n\tpointer.%[1]s()\n", name)
	}
	b.WriteString("\tprintln(value == *pointer, map[clashing_methods]bool{value: true}[*pointer], any(value) == any(*pointer))\n}\n")
	return b.String()
}

func asFields(names []string, _ []receiver) string {
	var b strings.Builder
	b.WriteString("type clashing_fields struct {\n")
	for _, name := range names {
		fmt.Fprintf(&b, "\t%s int\n", name)
	}
	b.WriteString("}\n\nfunc init() {\n\tvalue := clashing_fields{}\n\tpointer := &value\n\tsum := 0\n")
	for i, name := range names {
		fmt.Fprintf(&b, "\tvalue.%s = %d\n\tpointer.%[1]s++\n\tsum += value.%[1]s\n", name, i)
	}
	b.WriteString("\tprintln(sum, value == *pointer, map[clashing_fields]bool{value: true}[*pointer], any(value) == any(*pointer))\n}\n")
	return b.String()
}

const namesRustAlwaysSees = `
	AsMut AsRef Box Clone Copy Default DoubleEndedIterator Drop Eq Err ExactSizeIterator Extend Fn FnMut FnOnce
	From FromIterator Hash Into IntoIterator Iterator None Ok Option Ord PartialEq PartialOrd Result Send Sized
	Some String Sync ToOwned ToString TryFrom TryInto Unpin Vec Debug drop
	bool char str u8 u16 u32 u64 u128 usize i8 i16 i32 i64 i128 isize f32 f64
	alloc core std gort`

var (
	identifier = regexp.MustCompile(`[A-Za-z_][A-Za-z0-9_]*`)
	prelude    = regexp.MustCompile(`(?ms)^pub mod prelude \{.*?^}`)
	rustMacro  = regexp.MustCompile(`(?ms)^macro_rules! .*?^}`)
	quoted     = regexp.MustCompile("`([^`]*)`")
)

type checker struct {
	repository, translator, work, exe string
	isolate                           bool
}

func main() {
	work := flag.String("work", "", "keep the programs and build products in this folder")
	isolate := flag.Bool("isolate", false, "bisect failing programs to identify individual names")
	flag.Parse()
	clashes, err := check(flag.Args(), *work, *isolate)
	if err != nil {
		fmt.Fprintln(os.Stderr, "clashing-names:", err)
		os.Exit(1)
	}
	for _, clash := range clashes {
		fmt.Println(clash)
	}
	if len(clashes) > 0 {
		os.Exit(1)
	}
}

func check(chosen []string, work string, isolate bool) ([]string, error) {
	module, err := output("", "go", "env", "GOMOD")
	if err != nil {
		return nil, err
	}
	repository := filepath.Dir(module)
	if len(chosen) == 0 {
		entries, err := os.ReadDir(filepath.Join(repository, readable))
		if err != nil {
			return nil, err
		}
		for _, entry := range entries {
			if entry.IsDir() {
				chosen = append(chosen, filepath.Join(readable, entry.Name()))
			}
		}
		if len(chosen) == 0 {
			return nil, errors.New("no readable programs")
		}
	}
	if work == "" {
		work, err = os.MkdirTemp("", "go2rust-clashing-names-")
		if err != nil {
			return nil, err
		}
		defer os.RemoveAll(work)
	}
	work, err = filepath.Abs(work)
	if err != nil {
		return nil, err
	}
	exe, err := output(repository, "go", "env", "GOEXE")
	if err != nil {
		return nil, err
	}
	c := checker{repository: repository, translator: filepath.Join(work, "go2rust-rules"+exe), work: work, exe: exe, isolate: isolate}
	if _, err := output(c.repository, "go", "build", "-o", c.translator, "./cmd/go2rust-rules"); err != nil {
		return nil, err
	}
	unseen, err := c.namesUsedWithoutBeingWritten()
	if err != nil {
		return nil, err
	}
	var clashes []string
	for _, program := range chosen {
		source := filepath.Join(c.repository, program)
		names, err := c.namesOnlyInRust(source, unseen)
		if err != nil {
			return nil, err
		}
		hidden, err := localNames(source)
		if err != nil {
			return nil, err
		}
		for _, kind := range slices.Sorted(maps.Keys(declarations)) {
			sets := map[string][]string{"only in the Rust": names}
			if localsCanHide[kind] {
				sets["of its own locals"] = hidden
			}
			for _, what := range slices.Sorted(maps.Keys(sets)) {
				declared := sets[what]
				found, err := c.clashing(source, declared, declarations[kind])
				if err != nil {
					return nil, fmt.Errorf("%s with %s: %w", program, kind, err)
				}
				fmt.Printf("%s: %d names %s, as %s: %d clash\n", filepath.Base(program), len(declared), what, kind, len(found))
				for _, clash := range found {
					clashes = append(clashes, fmt.Sprintf("%s, a name %s, as %s: %s", filepath.Base(program), what, kind, clash))
				}
			}
		}
	}
	return clashes, nil
}

func (c checker) namesUsedWithoutBeingWritten() (map[string]bool, error) {
	names := map[string]bool{}
	addNames(names, namesRustAlwaysSees)
	exports := 0
	files, err := filepath.Glob(filepath.Join(c.repository, "rt", "src", "*.rs"))
	if err != nil {
		return nil, err
	}
	for _, file := range files {
		text, err := os.ReadFile(file)
		if err != nil {
			return nil, err
		}
		for _, macro := range rustMacro.FindAllString(string(text), -1) {
			addNames(names, macro)
		}
		for _, exported := range prelude.FindAllString(string(text), -1) {
			addNames(names, exported)
			exports++
		}
	}
	if exports != 1 {
		return nil, fmt.Errorf("found %d preludes in the runtime, and expected one", exports)
	}
	return names, nil
}

func (c checker) namesOnlyInRust(source string, unseen map[string]bool) ([]string, error) {
	out := filepath.Join(c.work, "plain", filepath.Base(source))
	if err := c.translate(source, out); err != nil {
		return nil, err
	}
	names := maps.Clone(unseen)
	crates, err := c.crates(source)
	if err != nil {
		return nil, err
	}
	for _, crate := range append(crates, out) {
		if err := eachFile(crate, ".rs", func(_, text string) error {
			addNames(names, text)
			return nil
		}); err != nil {
			return nil, err
		}
	}
	if err := eachFile(source, ".go", func(_, text string) error {
		for name := range goNames(text) {
			delete(names, name)
		}
		return nil
	}); err != nil {
		return nil, err
	}
	for _, name := range []string{"_", "init", "main"} {
		delete(names, name)
	}
	maps.DeleteFunc(names, func(name string, _ bool) bool { return token.IsKeyword(name) })
	return slices.Sorted(maps.Keys(names)), nil
}

func localNames(source string) ([]string, error) {
	locals, taken := map[string]bool{"_": true}, map[string]bool{"_": true, "init": true, "main": true}
	err := eachFile(source, ".go", func(path, text string) error {
		file, err := parser.ParseFile(token.NewFileSet(), path, text, 0)
		if err != nil {
			return err
		}
		for _, imported := range file.Imports {
			if imported.Name != nil {
				taken[imported.Name.Name] = true
				continue
			}
			taken[strings.Trim(imported.Path.Value[strings.LastIndex(imported.Path.Value, "/")+1:], `"`)] = true
		}
		for _, declaration := range file.Decls {
			switch d := declaration.(type) {
			case *ast.FuncDecl:
				if d.Recv == nil {
					taken[d.Name.Name] = true
				}
				addLocals(locals, d)
			case *ast.GenDecl:
				for _, spec := range d.Specs {
					switch s := spec.(type) {
					case *ast.TypeSpec:
						taken[s.Name.Name] = true
					case *ast.ValueSpec:
						for _, name := range s.Names {
							taken[name.Name] = true
						}
					case *ast.ImportSpec:
					default:
						return fmt.Errorf("%s: a declaration of a kind this doesn't know: %T", path, spec)
					}
				}
			default:
				return fmt.Errorf("%s: a declaration of a kind this doesn't know: %T", path, declaration)
			}
		}
		return nil
	})
	maps.DeleteFunc(locals, func(name string, _ bool) bool { return taken[name] })
	return slices.Sorted(maps.Keys(locals)), err
}

func receivers(file *ast.File) []receiver {
	var types []receiver
	for _, declaration := range file.Decls {
		group, ok := declaration.(*ast.GenDecl)
		if !ok || group.Tok != token.TYPE {
			continue
		}
		for _, spec := range group.Specs {
			typ := spec.(*ast.TypeSpec)
			_, isInterface := typ.Type.(*ast.InterfaceType)
			_, isPointer := typ.Type.(*ast.StarExpr)
			if typ.Assign.IsValid() || isInterface || isPointer {
				continue
			}
			types = append(types, receiver{typ.Name.Name, typ.TypeParams.NumFields()})
		}
	}
	return types
}

func addLocals(locals map[string]bool, function *ast.FuncDecl) {
	add := func(expressions ...ast.Expr) {
		for _, expression := range expressions {
			if name, ok := expression.(*ast.Ident); ok {
				locals[name.Name] = true
			}
		}
	}
	fields := func(lists ...*ast.FieldList) {
		for _, list := range lists {
			if list == nil {
				continue
			}
			for _, field := range list.List {
				for _, name := range field.Names {
					add(name)
				}
			}
		}
	}
	fields(function.Recv, function.Type.Params, function.Type.Results)
	ast.Inspect(function.Body, func(node ast.Node) bool {
		if literal, ok := node.(*ast.FuncLit); ok {
			fields(literal.Type.Params, literal.Type.Results)
		}
		if assignment, ok := node.(*ast.AssignStmt); ok && assignment.Tok == token.DEFINE {
			add(assignment.Lhs...)
		}
		if loop, ok := node.(*ast.RangeStmt); ok && loop.Tok == token.DEFINE {
			add(loop.Key, loop.Value)
		}
		if declared, ok := node.(*ast.ValueSpec); ok {
			for _, name := range declared.Names {
				add(name)
			}
		}
		return true
	})
}

func (c checker) crates(source string) ([]string, error) {
	packages, err := output(source, "go", "list", "-f", `{{if ne .Name "main"}}{{.ImportPath}}{{end}}`, "./...")
	if err != nil {
		return nil, err
	}
	var crates []string
	for _, path := range strings.Fields(packages) {
		found, err := filepath.Glob(filepath.Join(c.work, "cache", "*", rules.CrateName(path)))
		if err != nil {
			return nil, err
		}
		if len(found) != 1 {
			return nil, fmt.Errorf("%s: found %d crates for %s, and expected one", source, len(found), path)
		}
		crates = append(crates, found...)
	}
	return crates, nil
}

func addNames(names map[string]bool, text string) {
	for _, name := range identifier.FindAllString(text, -1) {
		names[name] = true
	}
}

func goNames(text string) map[string]bool {
	names := map[string]bool{}
	file := token.NewFileSet().AddFile("", -1, len(text))
	var tokens scanner.Scanner
	tokens.Init(file, []byte(text), nil, 0)
	for {
		_, kind, literal := tokens.Scan()
		if kind == token.EOF {
			return names
		}
		if kind == token.IDENT {
			names[literal] = true
		}
	}
}

func (c checker) clashing(source string, names []string, declare func([]string, []receiver) string) ([]string, error) {
	harmless := slices.Clone(names)
	var suspects []string
	for {
		complaint, err := c.try(source, harmless, declare)
		if err != nil {
			return nil, err
		}
		if complaint == "" {
			break
		}
		if !c.isolate {
			return nil, fmt.Errorf("%s\nrerun with -isolate to narrow down the names", complaint)
		}
		mentioned := map[string]bool{}
		for _, quote := range quoted.FindAllStringSubmatch(errorsOnly(complaint), -1) {
			addNames(mentioned, quote[1])
		}
		before := len(harmless)
		harmless = slices.DeleteFunc(harmless, func(name string) bool { return mentioned[name] })
		if len(harmless) == before {
			if before == 0 {
				return nil, errors.New(complaint)
			}
			suspects, harmless = names, nil
			break
		}
		for name := range mentioned {
			if slices.Contains(names, name) {
				suspects = append(suspects, name)
			}
		}
	}
	slices.Sort(suspects)
	clashes, _, err := c.guilty(source, harmless, slices.Compact(suspects), declare)
	return clashes, err
}

func (c checker) guilty(source string, harmless, suspects []string, declare func([]string, []receiver) string) (clashes, cleared []string, err error) {
	if len(suspects) == 0 {
		return nil, harmless, nil
	}
	together := slices.Concat(harmless, suspects)
	complaint, err := c.try(source, together, declare)
	if err != nil {
		return nil, nil, err
	}
	if complaint == "" {
		return nil, together, nil
	}
	if len(suspects) == 1 {
		return suspects, harmless, nil
	}
	half := len(suspects) / 2
	first, harmless, err := c.guilty(source, harmless, suspects[:half], declare)
	if err != nil {
		return nil, nil, err
	}
	second, harmless, err := c.guilty(source, harmless, suspects[half:], declare)
	return slices.Concat(first, second), harmless, err
}

func errorsOnly(complaint string) string {
	blocks := strings.Split(complaint, "\n\n")
	return strings.Join(slices.DeleteFunc(blocks, func(block string) bool { return strings.HasPrefix(block, "warning") }), "\n\n")
}

func (c checker) try(source string, names []string, declare func([]string, []receiver) string) (complaint string, err error) {
	program := filepath.Join(c.work, "declared", filepath.Base(source))
	if err := os.RemoveAll(program); err != nil {
		return "", err
	}
	if err := os.CopyFS(program, os.DirFS(source)); err != nil {
		return "", err
	}
	packages := map[string]string{}
	types := map[string][]receiver{}
	if err := eachFile(program, ".go", func(path, text string) error {
		file, err := parser.ParseFile(token.NewFileSet(), path, text, 0)
		if err != nil {
			return err
		}
		dir := filepath.Dir(path)
		packages[dir] = file.Name.Name
		types[dir] = append(types[dir], receivers(file)...)
		return nil
	}); err != nil {
		return "", err
	}
	for dir, name := range packages {
		var b strings.Builder
		fmt.Fprintf(&b, "package %s\n\n", name)
		b.WriteString(declare(names, types[dir]))
		if err := os.WriteFile(filepath.Join(dir, "clashing_names.go"), []byte(b.String()), 0o644); err != nil {
			return "", err
		}
	}
	if _, err := os.Stat(filepath.Join(program, "go.mod")); errors.Is(err, os.ErrNotExist) {
		if _, err := output(program, "go", "mod", "init", "example.com/"+filepath.Base(source)); err != nil {
			return "", err
		}
	}
	want, err := printed(program, "go", "run", ".")
	if err != nil {
		return "", err
	}
	out := filepath.Join(c.work, "translated", filepath.Base(source))
	if err := c.translate(program, out); err != nil {
		return err.Error(), nil
	}
	target := filepath.Join(c.work, "target")
	if _, err := output(out, "cargo", "build", "--quiet", "--target-dir", target); err != nil {
		return err.Error(), nil
	}
	got, err := printed(program, filepath.Join(target, "debug", filepath.Base(source)+c.exe))
	if err != nil {
		return err.Error(), nil
	}
	if got != want {
		return fmt.Sprintf("it prints\n%s\nand the Go\n%s", got, want), nil
	}
	return "", nil
}

func (c checker) translate(source, out string) error {
	_, err := output(c.repository, c.translator, "-runtime", filepath.Join(c.repository, "rt"), "-targets", runtime.GOOS+"/"+runtime.GOARCH, "-cache", filepath.Join(c.work, "cache"), source, out)
	return err
}

func eachFile(dir, extension string, visit func(path, text string) error) error {
	return filepath.WalkDir(dir, func(path string, entry fs.DirEntry, err error) error {
		if err != nil || entry.IsDir() || filepath.Ext(path) != extension {
			return err
		}
		text, err := os.ReadFile(path)
		if err != nil {
			return err
		}
		return visit(path, string(text))
	})
}

func printed(dir, name string, args ...string) (string, error) {
	cmd := exec.Command(name, args...)
	cmd.Dir = dir
	out, err := cmd.CombinedOutput()
	if err != nil {
		return "", fmt.Errorf("%s: %w\n%s", cmd, err, out)
	}
	return string(out), nil
}

func output(dir, name string, args ...string) (string, error) {
	cmd := exec.Command(name, args...)
	cmd.Dir = dir
	out, err := cmd.Output()
	if err != nil {
		var exit *exec.ExitError
		if errors.As(err, &exit) {
			return "", fmt.Errorf("%s: %w\n%s", cmd, err, exit.Stderr)
		}
		return "", err
	}
	return strings.TrimSpace(string(out)), nil
}
