package rules

import (
	"flag"
	"fmt"
	"go/types"
	"io/fs"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"slices"
	"strconv"
	"strings"
	"testing"

	"go2rust/facts"

	"golang.org/x/tools/go/packages"
)

var updateRuntimeMethods = flag.Bool("update-runtime-methods", false, "write rt/src/native/methods.rs from Go's source")

const runtimeMethodsFile = "../rt/src/native/methods.rs"

// TestRuntimeMethods checks the methods the runtime gives the types it
// writes by hand, as interfaces and reflect see them, against Go's source.
// The runtime's own tests check that each type's descriptor has them.
func TestRuntimeMethods(t *testing.T) {
	want := runtimeMethods(t)
	if *updateRuntimeMethods {
		if err := os.WriteFile(runtimeMethodsFile, []byte(want), 0o644); err != nil {
			t.Fatal(err)
		}
	}
	got, err := os.ReadFile(runtimeMethodsFile)
	if err != nil {
		t.Fatal(err)
	}
	g, w := strings.Split(string(got), "\n"), strings.Split(want, "\n")
	for i := range max(len(g), len(w)) {
		if i >= len(g) || i >= len(w) || g[i] != w[i] {
			t.Fatalf("%s is not what Go's source gives from line %d:\n  is      %q\n  want    %q\nRun go test ./rules -run TestRuntimeMethods -update-runtime-methods, and write the methods the runtime then lacks.",
				runtimeMethodsFile, i+1, g[min(i, len(g)):min(i+1, len(g))], w[min(i, len(w)):min(i+1, len(w))])
		}
	}
}

func nativePackages(t *testing.T) []*packages.Package {
	std, err := packages.Load(&packages.Config{Mode: packages.NeedName}, "std")
	if err != nil {
		t.Fatal(err)
	}
	if packages.PrintErrors(std) != 0 {
		t.Fatal("could not list the standard library")
	}
	var native []string
	for _, p := range std {
		if NativePackage(p.PkgPath) {
			native = append(native, p.PkgPath)
		}
	}
	if len(native) == 0 {
		t.Fatal("the standard library contained no native packages")
	}
	pkgs, err := packages.Load(&packages.Config{Mode: packages.NeedName | packages.NeedTypes | packages.NeedSyntax | packages.NeedTypesInfo | packages.NeedImports}, native...)
	if err != nil {
		t.Fatal(err)
	}
	slices.SortFunc(pkgs, func(a, b *packages.Package) int { return strings.Compare(a.PkgPath, b.PkgPath) })
	slices.Sort(native)
	if packages.PrintErrors(pkgs) != 0 || !slices.EqualFunc(pkgs, native, func(p *packages.Package, path string) bool { return p.PkgPath == path && p.Types != nil }) {
		t.Fatalf("did not load all the native packages: %v", native)
	}
	return pkgs
}

func runtimeMethods(t *testing.T) string {
	pkgs := nativePackages(t)
	src := readRuntime(t)
	var b, modules strings.Builder
	b.WriteString("#![allow(unused_imports)]\nuse crate as gort;\nuse crate::{Func, Map, Slice};\nuse super::{CheckMethods, RuntimeMethods};\n")
	for _, p := range pkgs {
		module := nativeModule(p.PkgPath)
		internal := strings.HasPrefix(p.PkgPath, "internal/")
		e := New(&facts.Facts{Types: &types.Info{}}, p.Types)
		var names []string
		var tables, checks strings.Builder
		for _, name := range p.Types.Scope().Names() {
			tn, ok := p.Types.Scope().Lookup(name).(*types.TypeName)
			if !ok || tn.IsAlias() {
				continue
			}
			if types.IsInterface(tn.Type()) {
				if tn.Exported() && !internal {
					names = append(names, e.objName(tn))
					var keys []string
					it := tn.Type().Underlying().(*types.Interface)
					for i := range it.NumMethods() {
						keys = append(keys, strconv.Quote(methodKey(it.Method(i))))
					}
					fmt.Fprintf(&checks, "check.check_interface::<%s>(&[%s]);\n", e.objName(tn), strings.Join(keys, ", "))
				}
				continue
			}
			n := tn.Type().(*types.Named)
			if (internal || !tn.Exported()) && !(exportedMethods(n) > 0 && src.has(module, p.Name, name)) {
				continue
			}
			names = append(names, e.objName(tn))
			var params string
			if tps := n.TypeParams(); tps.Len() > 0 {
				var ps []string
				for i := 0; i < tps.Len(); i++ {
					ps = append(ps, tparamName(tps.At(i))+": [crate::go::GoType + crate::mem::Zero]")
				}
				params = "<" + strings.Join(ps, ", ") + ">"
			}
			instance := e.objName(tn)
			if n := n.TypeParams().Len(); n > 0 {
				instance += "::<" + strings.Repeat("isize, ", n) + ">"
			}
			fmt.Fprintf(&checks, "check.check::<%s>();\n", instance)
			fmt.Fprintf(&tables, "\ncrate::go_metadata!(methods %s%s (%q)\n%s);\n", e.objName(tn), params, p.PkgPath, e.goTypeImpls(n))
		}
		if len(names) == 0 {
			if !internal {
				t.Fatalf("%s has no exported types: it did not load", p.PkgPath)
			}
			continue
		}
		fmt.Fprintf(&b, "\nmod %s {\nuse super::*;\nuse crate::prelude::*;\nuse crate::native::%s::{%s};\n%s\n#[inline]\npub fn check(check: &mut impl CheckMethods) {\n%s}\n}\n", module, module, strings.Join(names, ", "), tables.String(), checks.String())
		fmt.Fprintf(&modules, "%s::check(check);\n", module)
	}
	fmt.Fprintf(&b, "\n#[inline]\npub fn check(check: &mut impl CheckMethods) {\n%s}\n", modules.String())
	cmd := exec.Command("rustfmt", "--edition", "2024")
	cmd.Stdin = strings.NewReader(b.String())
	out, err := cmd.Output()
	if err != nil {
		t.Fatalf("rustfmt: %v\n%s", err, b.String())
	}
	return string(out)
}

func exportedMethods(n *types.Named) int {
	ms := types.NewMethodSet(types.NewPointer(n))
	exported := 0
	for i := 0; i < ms.Len(); i++ {
		if ms.At(i).Obj().Exported() {
			exported++
		}
	}
	return exported
}

type runtimeSource struct {
	all     string
	modules map[string]string
}

func readRuntime(t *testing.T) runtimeSource {
	src := runtimeSource{modules: map[string]string{}}
	var all strings.Builder
	err := filepath.WalkDir("../rt/src", func(path string, d fs.DirEntry, err error) error {
		if err != nil || filepath.Ext(path) != ".rs" || d.Name() == "methods.rs" {
			return err
		}
		b, err := os.ReadFile(path)
		all.Write(b)
		if filepath.Base(filepath.Dir(path)) == "native" {
			src.modules[strings.TrimSuffix(d.Name(), ".rs")] = string(b)
		}
		return err
	})
	if err != nil {
		t.Fatal(err)
	}
	src.all = all.String()
	return src
}

// has reports whether the runtime describes the type to interfaces and
// reflect under its Go name, or, for an internal package's type, whether
// that package's module declares it.
func (s runtimeSource) has(module, pkg, name string) bool {
	if strings.HasPrefix(module, "internal_") {
		return regexp.MustCompile(`\bstruct ` + name + `\b`).MatchString(s.modules[module])
	}
	return strings.Contains(s.all, `"`+pkg+"."+name+`"`)
}
