package main

import (
	"bytes"
	"crypto/sha256"
	"fmt"
	"go/ast"
	"go/importer"
	"go/parser"
	"go/printer"
	"go/token"
	"go/types"
	"io/fs"
	"maps"
	"os/exec"
	"path/filepath"
	"regexp"
	"runtime"
	"slices"
	"strings"
	"sync"
	"testing"

	"golang.org/x/tools/go/packages"

	"go2rust/rt"
)

func functionName(p *packages.Package, fd *ast.FuncDecl) string {
	name := fd.Name.Name
	if fd.Recv != nil {
		of := fd.Recv.List[0].Type
		if star, ok := of.(*ast.StarExpr); ok {
			of = star.X
		}
		name = types.ExprString(of) + "." + name
	}
	return p.PkgPath + "." + name
}

func TestWhatIsLeftOutAtStartHasNoVisibleEffect(t *testing.T) {
	const makesAValue = "it only makes a value"
	through := map[string]string{"os.newFileFromNewFile": "os.NewFile", "os.newFile": "os.NewFile"}
	reasons := map[string]struct{ reason, source string }{
		"errors.New":                  {makesAValue, "21032def82ea"},
		"internal/godebug.New":        {makesAValue, "840d2ffc2bc6"},
		"internal/reflectlite.TypeOf": {"it only reads a type", "c0e62f75d29f"},
		"os.Getwd":                    {"it reads the working directory and changes nothing", "db9f0eb4e7f1"},
		"os.NewFile":                  {"it opens Go's poller only for a file that doesn't block, which shows only in the numbers of files opened later; a program that can open one keeps it", "78af9b439efc"},
		"os.errDeadlineExceeded":      {makesAValue, "3174153eb554"},
		"os.errNoDeadline":            {makesAValue, "8c3d27b6731e"},
		"reflect.TypeFor":             {"it only reads a type", "95dfd63f6d95"},
		"reflect.TypeOf":              {"it only reads a type", "c0e62f75d29f"},
		"sync.OnceFunc":               {"it makes a function that has yet to be called", "8b2614edd2a2"},
		"sync.OnceValue":              {"it makes a function that has yet to be called", "ec6a100a1c78"},
		"sync.OnceValues":             {"it makes a function that has yet to be called", "e21edbf99173"},
		"syscall.LazyDLL.NewProc":     {"it makes a value, and Windows is asked for the function at its first call", "47b0384a9122"},
		"syscall.runtime_envs":        {"it copies the environment", "b0d6a43cd361"},
	}
	if got, want := slices.Sorted(maps.Keys(startsQuietly)), slices.Sorted(maps.Keys(reasons)); !slices.Equal(got, want) {
		t.Fatalf("left out at start: %q\nwith a reason:     %q", got, want)
	}
	read := map[string][]string{}
	for _, target := range []string{"linux/amd64", "windows/amd64"} {
		pkgs, err := load(packages.NeedName|packages.NeedSyntax|packages.NeedFiles|packages.NeedCompiledGoFiles|packages.NeedTypes, ".", target, parseBuildFlags(""), []string{"errors", "internal/godebug", "internal/reflectlite", "os", "reflect", "sync", "syscall"}, &sync.Map{})
		if err != nil {
			t.Fatal(err)
		}
		for _, p := range pkgs {
			for _, f := range p.Syntax {
				for _, d := range f.Decls {
					fd, ok := d.(*ast.FuncDecl)
					if !ok {
						continue
					}
					name := functionName(p, fd)
					if caller, ok := through[name]; ok {
						name = caller
					}
					if !startsQuietly[name] {
						continue
					}
					fd.Doc = nil
					var text bytes.Buffer
					if err := printer.Fprint(&text, token.NewFileSet(), fd); err != nil {
						t.Fatal(err)
					}
					read[name] = append(read[name], text.String())
				}
			}
		}
	}
	for name, why := range reasons {
		slices.Sort(read[name])
		source := fmt.Sprintf("%x", sha256.Sum256([]byte(strings.Join(read[name], "\n"))))[:12]
		if source != why.source {
			t.Errorf("%s: Go's source is %q and not the %q it was read as: does this still hold? %s", name, source, why.source, why.reason)
		}
	}
}

func TestEveryFunctionThatReturnsAFileOpensOne(t *testing.T) {
	numbersAFile := regexp.MustCompile(`^(n?fd|newfd|r?wfd|master)$`)
	readsOne := map[string]bool{"cmsgalignof": true, "netlinkrib": true}
	for _, target := range []string{"linux/amd64", "darwin/arm64"} {
		pkgs, err := load(packages.NeedName|packages.NeedSyntax|packages.NeedFiles|packages.NeedCompiledGoFiles|packages.NeedTypes, ".", target, parseBuildFlags(""), []string{"syscall", "internal/syscall/unix"}, &sync.Map{})
		if err != nil {
			t.Fatal(err)
		}
		for _, p := range pkgs {
			for _, f := range p.Syntax {
				for _, d := range f.Decls {
					fd, ok := d.(*ast.FuncDecl)
					if !ok || fd.Recv != nil || fd.Type.Results == nil {
						continue
					}
					for _, result := range fd.Type.Results.List {
						for _, name := range result.Names {
							if lower := strings.ToLower(fd.Name.Name); numbersAFile.MatchString(strings.ToLower(name.Name)) && !fileOpeners[lower] && !readsOne[lower] {
								t.Errorf("%s: %s.%s returns the file %s", target, p.PkgPath, fd.Name.Name, name.Name)
							}
						}
					}
				}
			}
		}
	}
}

func libraryOf(t *testing.T, main string) map[string]string {
	t.Helper()
	module := writeModule(t, map[string]string{"go.mod": "module program\n\ngo 1.27\n", "main.go": main})
	out := t.TempDir() + "/out"
	if _, err := printedBy(t, func() error { return runWhole(module, out, savedForTests, []string{"linux/amd64"}, false) }); err != nil {
		t.Fatal(err)
	}
	library := map[string]string{}
	for name, text := range readTree(t, out) {
		if inside, ok := strings.CutPrefix(name, "vendor/go/std/"); ok && strings.HasSuffix(name, ".rs") {
			crate := inside[:strings.LastIndex(inside, "/")]
			library[crate] += text
		}
	}
	return library
}

func declares(rust, name string) bool {
	return regexp.MustCompile(`\b(fn|struct|const|static|type|union) ` + regexp.QuoteMeta(name) + `\b`).MatchString(rust)
}

func TestAProgramCarriesOnlyWhatItUses(t *testing.T) {
	for _, test := range []struct {
		name, main    string
		kept, leftOut []string
		noCrates      []string
	}{
		{"a function", "package main\n\nimport \"strings\"\n\nfunc main() { println(strings.Repeat(\"a\", 3)) }\n",
			[]string{"strings Repeat", "strings Builder"}, []string{"strings Fields", "strings Reader", "strings Replacer"}, []string{"unicode", "os"}},
		{"a method called through an interface", "package main\n\nimport (\n\t\"io\"\n\t\"strings\"\n)\n\nfunc main() {\n\tvar r io.ByteReader = strings.NewReader(\"a\")\n\tb, _ := r.ReadByte()\n\tprintln(b)\n}\n",
			[]string{"strings ReadByte"}, []string{"strings ReadString", "strings UnreadRune", "strings Seek"}, []string{"os"}},
		{"what exits", "package main\n\nimport \"os\"\n\nfunc main() { os.Exit(3) }\n",
			[]string{"os Exit"}, []string{"os Args", "os Stdin", "os Getwd", "os ReadFile", "syscall Open"}, []string{"internal/godebug", "internal/runtime/maps", "internal/poll"}},
		{"arguments", "package main\n\nimport \"os\"\n\nfunc main() { println(len(os.Args)) }\n",
			[]string{"os Args", "os runtime_args"}, []string{"os Stdin", "os Exit"}, []string{"internal/runtime/maps"}},
		{"a file opened after the standard ones", "package main\n\nimport \"os\"\n\nfunc main() {\n\tf, _ := os.Open(\"a\")\n\tprintln(f.Fd())\n}\n",
			[]string{"os Stdin", "os Stdout", "os Stderr", "os NewFile"}, []string{"os Args", "os Getwd"}, nil},
		{"a map", "package main\n\nimport \"strings\"\n\nfunc main() { m := map[string]int{\"a\": 1}; println(m[strings.Repeat(\"a\", 1)]) }\n",
			[]string{"internal/runtime/maps Map"}, nil, []string{"os"}},
		{"a function reflect makes", "package main\n\nimport \"reflect\"\n\nfunc main() {\n\tmade := reflect.MakeFunc(reflect.TypeFor[func()](), func([]reflect.Value) []reflect.Value { return nil })\n\tmade.Interface().(func())()\n}\n",
			[]string{"reflect MakeFunc", "reflect assignTo"}, []string{"reflect callReflect"}, nil},
	} {
		t.Run(test.name, func(t *testing.T) {
			library := libraryOf(t, test.main)
			for _, which := range []struct {
				names []string
				want  bool
			}{{test.kept, true}, {test.leftOut, false}} {
				for _, one := range which.names {
					crate, name, _ := strings.Cut(one, " ")
					if got := declares(library[crate], name); got != which.want {
						t.Errorf("%s in %s: %t, want %t", name, crate, got, which.want)
					}
				}
			}
			for _, crate := range test.noCrates {
				if _, there := library[crate]; there {
					t.Errorf("it carries %s", crate)
				}
			}
		})
	}
}

func TestWhatTheRuntimeCallsByNameIsKept(t *testing.T) {
	var linked []string
	for _, called := range calledByTheRuntime {
		for _, symbol := range called {
			linked = append(linked, linkedPackage(symbol)+symbol[strings.LastIndex(symbol, "."):])
		}
	}
	var named []string
	if err := fs.WalkDir(rt.Source, "src", func(path string, d fs.DirEntry, err error) error {
		if err != nil || d.IsDir() {
			return err
		}
		rust, err := rt.Source.ReadFile(path)
		for _, m := range regexp.MustCompile(`method_entry\("([^"]+)"\)`).FindAllSubmatch(rust, -1) {
			named = append(named, string(m[1]))
		}
		return err
	}); err != nil {
		t.Fatal(err)
	}
	slices.Sort(linked)
	slices.Sort(named)
	if !slices.Equal(linked, slices.Compact(named)) {
		t.Errorf("the runtime calls %q by name, and calledByTheRuntime keeps %q", named, linked)
	}
}

func TestMethodsLookedUpByNameAllStay(t *testing.T) {
	const looks = "package main\n\nimport (\n\t\"reflect\"\n\t\"strings\"\n)\n\nfunc main() {\n\tt := reflect.TypeOf(strings.NewReader(\"\"))\n\tv := reflect.ValueOf(strings.NewReader(\"\"))\n\t_, _ = t, v\n\t%s\n}\n"
	for use, all := range map[string]bool{
		"println(t.NumMethod())":                         true,
		"println(t.Method(0).Name)":                      true,
		"println(v.MethodByName(\"Len\").IsValid())":     true,
		"for m := range t.Methods() { println(m.Name) }": true,
		"for m := range v.Methods() { println(m.Name) }": true,
		"println(t.Kind())":                              false,
	} {
		if got := declares(libraryOf(t, fmt.Sprintf(looks, use))["strings"], "UnreadRune"); got != all {
			t.Errorf("%s: UnreadRune is there: %t, want %t", use, got, all)
		}
	}
}

func holdsAMethod(t types.Type, seen map[types.Type]bool) bool {
	if seen[t] {
		return false
	}
	seen[t] = true
	switch t := types.Unalias(t).(type) {
	case *types.Named:
		return t.Obj().Name() == "Method" && t.Obj().Pkg() != nil && t.Obj().Pkg().Path() == "reflect" || holdsAMethod(t.Underlying(), seen)
	case *types.Pointer:
		return holdsAMethod(t.Elem(), seen)
	case *types.Slice:
		return holdsAMethod(t.Elem(), seen)
	case *types.Array:
		return holdsAMethod(t.Elem(), seen)
	case *types.Chan:
		return holdsAMethod(t.Elem(), seen)
	case *types.Map:
		return holdsAMethod(t.Key(), seen) || holdsAMethod(t.Elem(), seen)
	case *types.Signature:
		return holdsAMethod(t.Params(), seen) || holdsAMethod(t.Results(), seen)
	case *types.Tuple:
		for v := range t.Variables() {
			if holdsAMethod(v.Type(), seen) {
				return true
			}
		}
	case *types.Struct:
		for v := range t.Fields() {
			if holdsAMethod(v.Type(), seen) {
				return true
			}
		}
	case *types.Basic, *types.Interface, *types.TypeParam:
	default:
		panic(fmt.Sprintf("a type %T", t))
	}
	return false
}

func TestEveryWayReflectGivesMethodsIsKnown(t *testing.T) {
	pkgs, err := load(packages.LoadAllSyntax, ".", "linux/amd64", parseBuildFlags(""), []string{"reflect"}, &sync.Map{})
	if err != nil {
		t.Fatal(err)
	}
	var functions []*types.Func
	scope := pkgs[0].Types.Scope()
	for _, name := range scope.Names() {
		if !token.IsExported(name) {
			continue
		}
		switch o := scope.Lookup(name).(type) {
		case *types.Func:
			functions = append(functions, o)
		case *types.TypeName:
			for selection := range types.NewMethodSet(types.NewPointer(o.Type())).Methods() {
				functions = append(functions, selection.Obj().(*types.Func))
			}
			if in, ok := o.Type().Underlying().(*types.Interface); ok {
				functions = slices.AppendSeq(functions, in.Methods())
			}
		}
	}
	saysNothingOfOthers := map[string]bool{"IsExported": true}
	known := map[string]bool{}
	for _, f := range functions {
		if !f.Exported() {
			continue
		}
		gives := strings.Contains(f.Name(), "Method") || holdsAMethod(f.Signature().Results(), map[types.Type]bool{})
		if gives && !looksUpMethods(f) && !saysNothingOfOthers[f.Name()] {
			t.Errorf("%s can give methods the program doesn't name", f.FullName())
		}
		known[f.Name()] = known[f.Name()] || looksUpMethods(f)
	}
	for _, name := range []string{"NumMethod", "Method", "MethodByName", "Methods"} {
		if !known[name] {
			t.Errorf("reflect's %s wasn't found", name)
		}
	}
}

func versionOf(t *testing.T, main, crate string) string {
	t.Helper()
	module := writeModule(t, map[string]string{"go.mod": "module program\n\ngo 1.27\n", "main.go": main})
	out := t.TempDir() + "/out"
	if _, err := printedBy(t, func() error { return runWhole(module, out, savedForTests, []string{"linux/amd64"}, false) }); err != nil {
		t.Fatal(err)
	}
	version := regexp.MustCompile(`(?m)^version = "(.*)"$`).FindStringSubmatch(readTree(t, out)[crate+"/Cargo.toml"])
	if version == nil {
		t.Fatalf("%s has no version", crate)
	}
	return version[1]
}

func TestProgramsSharingABuildFolderShareOnlyEqualCrates(t *testing.T) {
	const uses = "package main\n\nimport \"strings\"\n\nfunc main() { println(%s) }\n"
	repeat := versionOf(t, fmt.Sprintf(uses, `strings.Repeat("a", 2)`), "vendor/go/std/strings")
	again := versionOf(t, fmt.Sprintf(uses, `strings.Repeat("b", 3)`), "vendor/go/std/strings")
	fields := versionOf(t, fmt.Sprintf(uses, `len(strings.Fields("a b"))`), "vendor/go/std/strings")
	if repeat != again {
		t.Errorf("one content has two versions, %s and %s", repeat, again)
	}
	if repeat == fields {
		t.Errorf("two contents have one version, %s", repeat)
	}
}

func TestImportsOnlyWhatWasCutNeededAreDropped(t *testing.T) {
	const cut = "func Unused(x string) string { return ToLower(x) }"
	for _, test := range []struct {
		name, imports, kept string
		left                []string
	}{
		{"a dot import nothing uses", `. "strings"`, `func Used(x string) string { return x }`, nil},
		{"a dot import still used", `. "strings"`, `func Used(x string) string { return ToUpper(x) }`, []string{`. "strings"`}},
		{"the same package by name", `. "strings"; s "strings"`, `func Used(x string) string { return s.ToUpper(x) }`, []string{`s "strings"`}},
		{"the same package both ways", `. "strings"; s "strings"`, `func Used(x string) string { return s.ToUpper(ToTitle(x)) }`, []string{`. "strings"`, `s "strings"`}},
		{"a type behind a dot import", `. "strings"`, `type Used struct{ Builder }`, []string{`. "strings"`}},
	} {
		t.Run(test.name, func(t *testing.T) {
			fset := token.NewFileSet()
			f, err := parser.ParseFile(fset, "lib.go", "package lib; import ("+test.imports+"); "+test.kept+"; "+cut, 0)
			if err != nil {
				t.Fatal(err)
			}
			config := types.Config{Importer: importer.ForCompiler(fset, "source", nil)}
			info := &types.Info{Uses: map[*ast.Ident]types.Object{}, Defs: map[*ast.Ident]types.Object{}, Implicits: map[ast.Node]types.Object{}}
			if _, err := config.Check("lib", fset, []*ast.File{f}, info); err != nil {
				t.Fatal(err)
			}
			f.Decls = f.Decls[:len(f.Decls)-1]
			dropUnusedImports(f, info)
			if _, err := config.Check("lib", fset, []*ast.File{f}, nil); err != nil {
				t.Error(err)
			}
			var left []string
			for _, s := range f.Imports {
				left = append(left, s.Name.Name+" "+s.Path.Value)
			}
			if !slices.Equal(left, test.left) {
				t.Errorf("left %q, want %q", left, test.left)
			}
		})
	}
}

func TestTheSmallestRuntimeHasNothingUnused(t *testing.T) {
	module := writeModule(t, map[string]string{"go.mod": "module program\n\ngo 1.27\n", "main.go": "package main\n\nfunc main() { println(1) }\n"})
	out := t.TempDir() + "/out"
	if _, err := printedBy(t, func() error {
		return runWhole(module, out, savedForTests, []string{runtime.GOOS + "/" + runtime.GOARCH}, false)
	}); err != nil {
		t.Fatal(err)
	}
	check := exec.Command("cargo", "check", "--quiet", "--target-dir", t.TempDir())
	check.Dir = filepath.Join(out, "vendor", "go", "gort")
	if said, err := check.CombinedOutput(); err != nil || len(said) > 0 {
		t.Errorf("cargo check: %v\n%s", err, said)
	}
}
