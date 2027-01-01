package plain

import (
	"go/ast"
	"go/types"
	"reflect"
	"slices"

	"golang.org/x/tools/go/packages"

	"go2rust/order"
)

type judging struct {
	pkgs        []*packages.Package
	judges      []*judge
	names       []string
	local       map[string]string
	underscores map[types.Object]int
}

type programPlans struct {
	ordered   map[types.Object]string
	logPrefix string
	starts    startPlan
}

func (g judging) settle() (programPlans, []Refusal) {
	if _, reasons := g.run(false); len(reasons) > 0 {
		return programPlans{}, reasons
	}
	ordered := g.order()
	plans, reasons := g.run(true)
	plans.ordered = ordered
	return plans, reasons
}

func (g judging) order() map[types.Object]string {
	ordered := map[types.Object]string{}
	for i, p := range g.pkgs {
		j := g.judges[i]
		j.restores = append(j.restores, restorePackage(p))
		known := knownVariables(p)
		order.Package(p.TypesInfo, p.Types, p.Syntax, j.standardError())
		j.keepListsInPlace(known)
		for _, obj := range p.TypesInfo.Defs {
			if _, ok := obj.(*types.Var); ok && !known[obj] {
				ordered[obj] = ""
			}
		}
	}
	return ordered
}

func (g judging) run(named bool) (programPlans, []Refusal) {
	for i, p := range g.pkgs {
		g.judges[i] = openProgram(p, g.local, g.underscores, g.judges[i])
	}
	planTogether(g.judges, named)
	for i, j := range g.judges {
		j.inspect()
		if len(j.Syntax) > 0 {
			name := g.names[i]
			if slices.Contains(g.names[:i], name) {
				j.no(j.Syntax[0], "another package has the same module name "+name)
			}
			if name != "main" && slices.Contains(written, name) {
				j.no(j.Syntax[0], "Rust already uses the module name "+name)
			}
		}
	}
	checkParallelExits(g.judges)
	forbidScanComparisons(g.judges)
	forbidReadersBesideScans(g.judges)
	plans := programPlans{logPrefix: planLog(g.judges), starts: planStarts(g.judges)}
	var reasons []Refusal
	for _, j := range g.judges {
		reasons = append(reasons, j.whys...)
		for id, obj := range j.TypesInfo.Uses {
			if slices.ContainsFunc(g.judges, func(other *judge) bool {
				return other.Types != j.Types && (other.pathFunctions[obj] != notPath || packageVariable(obj) && other.pathValues[obj] != notPath)
			}) {
				reasons = append(reasons, Refusal{Position: j.Fset.PositionFor(id.Pos(), false), Reason: "it uses a path from another package"})
			}
			if slices.ContainsFunc(g.judges, func(other *judge) bool {
				return other.Types != j.Types && other.handlesLines(obj)
			}) {
				reasons = append(reasons, Refusal{Position: j.Fset.PositionFor(id.Pos(), false), Reason: "another package's function takes or returns file text, which may contain bytes outside UTF-8"})
			}
		}
	}
	if len(g.pkgs) > 0 && !slices.Contains(g.names, "main") {
		reasons = append(reasons, Refusal{Reason: "the packages have no main program"})
	}
	return plans, inOrder(reasons)
}

func restorePackage(p *packages.Package) func() {
	var restores []func()
	for _, in := range p.TypesInfo.InitOrder {
		was := in.Rhs
		restores = append(restores, func() { in.Rhs = was })
	}
	for _, f := range p.Syntax {
		for n := range ast.Preorder(f) {
			at := reflect.ValueOf(n).Elem()
			was := reflect.New(at.Type()).Elem()
			was.Set(at)
			for i := range was.NumField() {
				if list := was.Field(i); list.Kind() == reflect.Slice && !list.IsNil() {
					list.Set(reflect.AppendSlice(reflect.MakeSlice(list.Type(), 0, list.Len()), list))
				}
			}
			restores = append(restores, func() { at.Set(was) })
		}
	}
	return func() {
		for _, restore := range restores {
			restore()
		}
	}
}
