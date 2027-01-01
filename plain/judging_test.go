package plain

import (
	"fmt"
	"go/ast"
	"go/types"
	"os"
	"path/filepath"
	"reflect"
	"slices"
	"strings"
	"testing"

	"golang.org/x/tools/go/packages"
)

const reordered = `package main
import ("errors";"fmt")
func check(s string) error { if s == "" { return errors.New("empty") }; return nil }
func pick() int { return 1 }
func main() {
	names, sizes := []string{"a"}, []int{2}
	fmt.Println(names[0], check(names[0]) == nil)
	if err := check(names[0]); err != nil { fmt.Println(err) } else if sizes[0] > pick() { fmt.Println("more") }
}`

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

func TestPlansAreOfTheTreeThatIsWritten(t *testing.T) {
	tried := 0
	for _, kind := range []string{"values", "accepted"} {
		folders, err := filepath.Glob(filepath.Join("..", "cmd", "go2rust", "testdata", "plain", kind, "*"))
		if err != nil {
			t.Fatal(err)
		}
		for _, folder := range folders {
			program, err := os.ReadFile(filepath.Join(folder, "main.go"))
			files, _ := filepath.Glob(filepath.Join(folder, "*"))
			if err != nil || len(files) != 1 {
				continue
			}
			judges := make([]*judge, 1)
			if out := emit([]*packages.Package{checked(t, string(program))}, judges); len(out.Refusals) > 0 {
				t.Errorf("%s: %v", folder, out.Refusals)
				continue
			}
			tried++
			if found := outdated(judges[0]); len(found) > 0 {
				t.Errorf("%s: a plan isn't of the tree that is written:\n%s", folder, strings.Join(found, "\n"))
			}
		}
	}
	if tried < 20 {
		t.Errorf("only %d programs were tried", tried)
	}
}

func TestNoPlanIsKeptFromBeforeOrder(t *testing.T) {
	g := judging{pkgs: []*packages.Package{checked(t, reordered)}, judges: make([]*judge, 1), names: []string{"main"}, local: map[string]string{"main": "main"}, underscores: map[types.Object]int{}}
	if _, reasons := g.run(); len(reasons) > 0 {
		t.Fatal(reasons)
	}
	before := g.judges[0]
	g.order()
	if len(outdated(before)) == 0 {
		t.Error("a judge from before order isn't found outdated")
	}
	if _, reasons := g.run(); len(reasons) > 0 {
		t.Fatal(reasons)
	}
	carried := []string{"Package", "local", "underscores", "receivers", "restores", "leftOut"}
	var compare func(reflect.Value, reflect.Value)
	compare = func(old, now reflect.Value) {
		for i := range old.NumField() {
			a, b, name := old.Field(i), now.Field(i), old.Type().Field(i).Name
			switch a.Kind() {
			case reflect.Struct:
				compare(a, b)
			case reflect.Map, reflect.Pointer, reflect.Slice:
				if !a.IsNil() && a.Pointer() == b.Pointer() && !slices.Contains(carried, name) {
					t.Errorf("%s is kept from before order", name)
				}
			}
		}
	}
	compare(reflect.ValueOf(before).Elem(), reflect.ValueOf(g.judges[0]).Elem())
}
