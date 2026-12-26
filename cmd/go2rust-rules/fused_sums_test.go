package main

import (
	"path"
	"strings"
	"sync"
	"testing"

	"golang.org/x/tools/go/packages"

	"go2rust/order"
)

func knownRelease(t *testing.T) *fusedSums {
	t.Helper()
	release, err := checkRelease(".")
	if err != nil {
		t.Fatal(err)
	}
	if _, err := knownFusedSums.ReadFile("fused_sums/" + release + ".txt"); err != nil {
		t.Fatalf("no list of the sums %s rounds once on ARM: %v", release, err)
	}
	return fusedSumsFor(".", t.TempDir(), release)
}

func TestEveryFusedSumIsRoundedOnce(t *testing.T) {
	sums := knownRelease(t)
	paths := map[string]string{}
	for file := range sums.places {
		paths[path.Dir(file)] = file
	}
	var parsed sync.Map
	pkgs, err := load(packages.LoadAllSyntax, ".", "linux/arm64", parseBuildFlags(""), sortedPaths(paths), &parsed)
	if err != nil {
		t.Fatal(err)
	}
	changed := 0
	packages.Visit(pkgs, nil, func(p *packages.Package) {
		if paths[p.PkgPath] == "" {
			return
		}
		order.Package(p.TypesInfo, p.Types, p.Syntax)
		before := 0
		for _, file := range p.Syntax {
			before += len(sums.in(p.Fset, file))
		}
		left := sums.roundOnce(p)
		changed += before - len(left)
		for _, at := range left {
			t.Errorf("%s keeps both roundings", at)
		}
	})
	if changed == 0 {
		t.Error("no sum was changed")
	}
	t.Logf("%d sums round once", changed)
}

func TestAnInlinedSumIsListedOnlyWhereItsFunctionMergesIt(t *testing.T) {
	found := map[string]map[order.Place]order.Merged{}
	addFusedSums(found, strings.Join([]string{
		"# math",
		"/go/src/math/a.go:1:2 [bisect-match 0x1]",
		"fmahash triggered /go/src/math/a.go:10:2 0101",
		"fmahash triggered /go/src/math/a.go:9:20 0101",
		`fmahash triggered C:\go\src\math\b.go:3:4 0101`,
		"fmahash triggered /go/src/math/c.go:5:6; /go/src/math/a.go:7:8 0101",
	}, "\n"))
	found["math/a.go"][order.Place{Line: 9, Column: 20}] = order.LeftProduct
	text := string(formatFusedSums(found))
	if want := "math/a.go 9:20< 10:2\nmath/b.go 3:4\n"; text != want {
		t.Errorf("listed %q, want %q", text, want)
	}
	places := parseFusedSums(text)
	if len(places["math/a.go"]) != 2 || places["math/a.go"][order.Place{Line: 9, Column: 20}] != order.LeftProduct {
		t.Errorf("read back %v", places)
	}
}

func TestTheListIsTheCompilers(t *testing.T) {
	if testing.Short() {
		t.Skip("builds the standard library")
	}
	sums := knownRelease(t)
	text, err := listFusedSums()
	if err != nil {
		t.Fatal(err)
	}
	if unmarked := strings.NewReplacer("<", "", ">", "").Replace(sums.text); string(text) != unmarked {
		t.Errorf("the compiler's list differs from fused_sums/: it is\n%s", text)
	}
}
