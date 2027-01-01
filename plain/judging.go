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
	logPrefix string
	starts    startPlan
}

func (g judging) settle() (programPlans, []Refusal) {
	if _, reasons := g.run(); len(reasons) > 0 {
		return programPlans{}, reasons
	}
	g.order()
	return g.run()
}

func (g judging) order() {
	for i, p := range g.pkgs {
		j := g.judges[i]
		j.restores = append(j.restores, restorePackage(p))
		order.Package(p.TypesInfo, p.Types, p.Syntax, j.standardError())
	}
}

func (g judging) run() (programPlans, []Refusal) {
	for i, p := range g.pkgs {
		g.judges[i] = openProgram(p, g.local, g.underscores, g.judges[i])
	}
	planBoxes(g.judges)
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
				reasons = append(reasons, Refusal{j.Fset.PositionFor(id.Pos(), false), "it uses a path from another package"})
			}
			if slices.ContainsFunc(g.judges, func(other *judge) bool {
				return other.Types != j.Types && other.handlesLines(obj)
			}) {
				reasons = append(reasons, Refusal{j.Fset.PositionFor(id.Pos(), false), "another package's function takes or returns file text, which may contain bytes outside UTF-8"})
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
