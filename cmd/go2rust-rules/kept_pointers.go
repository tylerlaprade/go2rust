package main

import (
	"fmt"
	"go/types"
	"os"
	"path/filepath"
	"slices"
	"strings"

	"go2rust/facts"
	"go2rust/order"
	"golang.org/x/tools/go/packages"
)

type addressedVariables string

const (
	addressedOnStack addressedVariables = "stack"
	addressedOnHeap  addressedVariables = "heap"
	addressedWatched addressedVariables = "watched"
)

const addressedVariablesSetting = "GO2RUST_ADDRESSED_VARIABLES"

func addressedVariablesFromEnvironment() (addressedVariables, error) {
	switch where := addressedVariables(os.Getenv(addressedVariablesSetting)); where {
	case "":
		return addressedOnStack, nil
	case addressedOnStack, addressedOnHeap, addressedWatched:
		return where, nil
	default:
		return "", fmt.Errorf("%s is %q; it takes %s, %s or %s", addressedVariablesSetting, where, addressedOnStack, addressedOnHeap, addressedWatched)
	}
}

const keptPointersFile = ".go2rust-kept-pointers"

func keptPointersLines(target string, kept map[*types.Func][]bool) []string {
	var lines []string
	for fn, params := range kept {
		if !slices.Contains(params, false) {
			continue
		}
		marks := make([]byte, len(params))
		for i, keeps := range params {
			marks[i] = '-'
			if keeps {
				marks[i] = 'k'
			}
		}
		lines = append(lines, target+" "+string(marks)+" "+fn.FullName())
	}
	slices.Sort(lines)
	return lines
}

func (t *translator) learnKeptPointers(lines []string) {
	for _, line := range lines {
		target, rest, _ := strings.Cut(line, " ")
		marks, name, ok := strings.Cut(rest, " ")
		if !ok || target != t.target {
			continue
		}
		kept := make([]bool, len(marks))
		for i := range marks {
			kept[i] = marks[i] != '-'
		}
		t.kept[name] = kept
	}
}

func (t *translator) learnKeptPointersOf(dir string) error {
	text, err := os.ReadFile(filepath.Join(dir, keptPointersFile))
	if err != nil {
		return err
	}
	t.learnKeptPointers(strings.Split(string(text), "\n"))
	return nil
}

func keptPointersOf(versions []*crate) string {
	var lines []string
	for _, c := range versions {
		lines = append(lines, c.kept...)
	}
	return strings.Join(lines, "\n")
}

func (t *translator) keptBy(fn *types.Func) []bool {
	return t.kept[fn.Origin().FullName()]
}

func (t *translator) factsOf(p *packages.Package) (*facts.Facts, []string) {
	if t.addressed == addressedOnHeap {
		return facts.Compute(p.TypesInfo, p.Syntax, nil), nil
	}
	lines := keptPointersLines(t.target, facts.PointersFunctionsKeep(p.TypesInfo, p.Syntax, t.keptBy))
	t.learnKeptPointers(lines)
	f := facts.Compute(p.TypesInfo, p.Syntax, t.keptBy)
	if t.addressed == addressedWatched {
		order.WatchVariables(p.Fset, p.TypesInfo, p.Types, p.Syntax, f)
		f = facts.Compute(p.TypesInfo, p.Syntax, nil)
	}
	return f, lines
}
