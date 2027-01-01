package plain

import (
	"fmt"
	"go/ast"
	"go/types"
	"maps"
	"os"
	"path/filepath"
	"reflect"
	"slices"
	"strings"
	"testing"

	"golang.org/x/tools/go/packages"
)

func outdated(j *judge) []string {
	now := map[uintptr]uintptr{}
	for _, f := range j.Syntax {
		var way []uintptr
		ast.Inspect(f, func(n ast.Node) bool {
			if n == nil {
				way = way[:len(way)-1]
				return true
			}
			at := reflect.ValueOf(n).Pointer()
			now[at] = 0
			if len(way) > 0 {
				now[at] = way[len(way)-1]
			}
			way = append(way, at)
			return true
		})
	}
	var found []string
	for n, parent := range j.parents {
		if at, ok := now[reflect.ValueOf(n).Pointer()]; !ok || at != reflect.ValueOf(parent).Pointer() {
			found = append(found, fmt.Sprintf("parents: %T", n))
		}
	}
	plans, nodes := reflect.TypeFor[judge]().PkgPath(), reflect.TypeFor[ast.Ident]().PkgPath()
	seen := map[uintptr]bool{}
	var look func(string, reflect.Value)
	look = func(name string, v reflect.Value) {
		switch v.Kind() {
		case reflect.Interface:
			look(name, v.Elem())
		case reflect.Pointer:
			if v.IsNil() || v.Type().Elem().PkgPath() != plans && v.Type().Elem().PkgPath() != nodes {
				return
			}
			if v.Type().Elem().PkgPath() == nodes {
				if _, ok := now[v.Pointer()]; !ok {
					found = append(found, name+": "+v.Type().String())
				}
			} else if !seen[v.Pointer()] {
				seen[v.Pointer()] = true
				look(name, v.Elem())
			}
		case reflect.Map:
			for _, key := range v.MapKeys() {
				look(name, key)
				look(name, v.MapIndex(key))
			}
		case reflect.Slice:
			for i := range v.Len() {
				look(name, v.Index(i))
			}
		case reflect.Struct:
			for i := range v.NumField() {
				if v.Type().PkgPath() == plans && v.Type().Field(i).Name != "parents" {
					look(v.Type().Field(i).Name, v.Field(i))
				}
			}
		}
	}
	look("judge", reflect.ValueOf(j))
	slices.Sort(found)
	return slices.Compact(found)
}

func programs(t *testing.T) map[string]string {
	all := map[string]string{"a generator": "package main\nimport (\"fmt\";\"math/rand\";\"time\")\nfunc main(){r:=rand.New(rand.NewSource(time.Now().Unix()));l:=[]int{2};fmt.Println(l[0],r.Intn(l[0]))}"}
	for _, kind := range strings.Fields("accepted collections console environment files goroutines input log networks paths pointers records values") {
		folders, err := filepath.Glob(filepath.Join("..", "cmd", "go2rust", "testdata", "plain", kind, "*", "main.go"))
		if err != nil || len(folders) == 0 {
			t.Fatalf("no programs in %s: %v", kind, err)
		}
		for _, name := range folders {
			program, err := os.ReadFile(name)
			if err != nil {
				t.Fatal(err)
			}
			if !severalPackages(filepath.Dir(name)) {
				all[filepath.Dir(name)] = string(program)
			}
		}
	}
	return all
}

func severalPackages(folder string) bool {
	beside, _ := filepath.Glob(filepath.Join(folder, "*.go"))
	below, _ := filepath.Glob(filepath.Join(folder, "*", "*.go"))
	return len(beside)+len(below) > 1
}

func TestPlansAreOfTheTreeThatIsWritten(t *testing.T) {
	for folder, program := range programs(t) {
		judges := make([]*judge, 1)
		if out := emit([]*packages.Package{checked(t, program)}, judges); len(out.Refusals) > 0 {
			t.Errorf("%s: %v", folder, out.Refusals)
		} else if found := outdated(judges[0]); len(found) > 0 {
			t.Errorf("%s: a plan isn't of the tree that is written:\n%s", folder, strings.Join(found, "\n"))
		}
	}
}

func TestNoPlanIsKeptFromBeforeOrder(t *testing.T) {
	filledWhileWriting := []string{"active", "keptPath", "scannerCalls"}
	working := []string{"sources", "whys"}
	carried := []string{"Package", "local", "underscores", "receivers", "restores", "leftOut"}
	tried := map[string]bool{}
	var compare func(string, reflect.Value, reflect.Value)
	compare = func(folder string, old, now reflect.Value) {
		for i := range old.NumField() {
			a, b, name := old.Field(i), now.Field(i), old.Type().Field(i).Name
			switch a.Kind() {
			case reflect.Struct:
				compare(folder, a, b)
			case reflect.Map, reflect.Pointer, reflect.Slice:
				if slices.Contains(carried, name) {
					continue
				}
				filled := !a.IsNil() && (a.Kind() == reflect.Pointer || a.Len() > 0)
				tried[name] = tried[name] || filled
				if filled && a.Pointer() == b.Pointer() {
					t.Errorf("%s: %s is kept from before order", folder, name)
				}
			}
		}
	}
	for folder, program := range programs(t) {
		g := judging{pkgs: []*packages.Package{checked(t, program)}, judges: make([]*judge, 1), names: []string{"main"}, local: map[string]string{}, underscores: map[types.Object]int{}}
		if _, reasons := g.run(false); len(reasons) > 0 {
			t.Errorf("%s: %v", folder, reasons)
			continue
		}
		before := g.judges[0]
		g.order()
		if _, reasons := g.run(true); len(reasons) > 0 {
			t.Errorf("%s: %v", folder, reasons)
			continue
		}
		compare(folder, reflect.ValueOf(before).Elem(), reflect.ValueOf(g.judges[0]).Elem())
	}
	for _, name := range slices.Sorted(maps.Keys(tried)) {
		if !tried[name] && !slices.Contains(slices.Concat(filledWhileWriting, working), name) {
			t.Errorf("no program fills in %s", name)
		}
	}
}

func TestOnlyOperandsReachThePlans(t *testing.T) {
	p := checked(t, `package main
import "fmt"
var n = ((2))
func main(){x:=n;fmt.Println((x+1)*((x-1)))}`)
	j := openProgram(p, nil, map[types.Object]int{}, nil)
	for _, f := range j.Syntax {
		for node := range ast.Preorder(f) {
			if _, ok := node.(*ast.ParenExpr); ok {
				t.Fatal("parentheses left in the program")
			}
		}
	}
	for _, init := range j.TypesInfo.InitOrder {
		if _, ok := init.Rhs.(*ast.ParenExpr); ok {
			t.Error("parentheses left in a package initializer")
		}
	}
	if text := onOneLine(rendered(Emit(p))); !strings.Contains(text, "(x + 1) * (x - 1)") {
		t.Error(text)
	}
}

func TestParenthesesKeepTheReasonForARefusal(t *testing.T) {
	for _, call := range []string{"fmt.Sprintf", "(fmt.Sprintf)", "((fmt.Sprintf))"} {
		p := checked(t, `package main
import "fmt"
func main(){x:="%d";`+call+`(x,1)}`)
		out := Emit(p)
		if len(out.Refusals) != 1 || out.Refusals[0].Reason != "what a pattern prints isn't written out" {
			t.Errorf("%s: %v", call, out.Refusals)
		}
	}
}
