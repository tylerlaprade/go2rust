package rules

import (
	"flag"
	"go/ast"
	"go/types"
	"os"
	"slices"
	"strings"
	"testing"
)

var updateRuntimeShapes = flag.Bool("update-runtime-shapes", false, "write rt/src/native/shapes.rs from Go's source")

const runtimeShapesFile = "../rt/src/native/shapes.rs"

// TestRuntimeShapes checks the unnamed types the runtime declares for the
// packages it writes by hand against those that Go's packages export.
func TestRuntimeShapes(t *testing.T) {
	declared := map[string]string{}
	for _, p := range nativePackages(t) {
		exported := &types.Info{Defs: map[*ast.Ident]types.Object{}}
		for _, name := range p.Types.Scope().Names() {
			if o := p.Types.Scope().Lookup(name); o.Exported() && !strings.HasPrefix(p.PkgPath, "internal/") {
				exported.Defs[ast.NewIdent(name)] = o
			}
		}
		for _, shape := range UsedShapes(exported, p.Types) {
			if ShapeHome(shape) == nil {
				declared[ShapeName(shape)] = shapeEmitter().shapeDecl(shape)
			}
		}
	}
	names := sortedKeys(declared)
	if !slices.Equal(names, NativeShapes()) {
		t.Errorf("NativeShapes is %q, and Go's packages export %q", NativeShapes(), names)
	}
	want := "#![allow(nonstandard_style, unused_variables)]\nuse crate as gort;\nuse crate::prelude::*;\n"
	for _, name := range names {
		want += "\n" + declared[name]
	}
	if *updateRuntimeShapes {
		if err := os.WriteFile(runtimeShapesFile, []byte(want), 0o644); err != nil {
			t.Fatal(err)
		}
	}
	got, err := os.ReadFile(runtimeShapesFile)
	if err != nil {
		t.Fatal(err)
	}
	if string(got) != want {
		t.Errorf("%s is not what Go's source gives: run go test ./rules -run TestRuntimeShapes -update-runtime-shapes", runtimeShapesFile)
	}
}
