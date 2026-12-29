package main

import (
	"go/types"

	"golang.org/x/tools/go/packages"

	"go2rust/prints"
)

type printing struct {
	needed  map[string]bool
	settled map[string]bool
	fmtOf   map[*packages.Package]*packages.Package
}

func (d *printing) decide(roots []*packages.Package) {
	if d.settled == nil {
		d.settled = map[string]bool{}
	}
	if d.fmtOf == nil {
		d.fmtOf = map[*packages.Package]*packages.Package{}
	}
	packages.Visit(roots, translatesImports, func(p *packages.Package) {
		imported := p.Imports["fmt"]
		if imported == nil || isPrinter(imported) || !translatesImports(p) {
			return
		}
		d.settled[p.ID] = !d.needed[p.ID] && prints.Settled(p.TypesInfo, p.Syntax)
		if d.settled[p.ID] {
			p.Imports["fmt"] = &packages.Package{ID: prints.Printer, PkgPath: prints.Printer, Name: "fmt", Types: prints.UsePrinter(p.Types, p.TypesInfo), TypesInfo: &types.Info{}}
			d.fmtOf[p] = imported
		}
	})
}

func isPrinter(p *packages.Package) bool { return p.PkgPath == prints.Printer }

func neededElsewhere(translators []*translator) map[string]bool {
	needed := map[string]bool{}
	for _, t := range translators {
		for id, settled := range t.printing.settled {
			for _, other := range translators {
				if othersSettled, imports := other.printing.settled[id]; settled && imports && !othersSettled {
					needed[id] = true
				}
			}
		}
	}
	return needed
}

func (t *translator) again(needFmt map[string]bool) *translator {
	for id := range t.printing.needed {
		needFmt[id] = true
	}
	return &translator{target: t.target, tree: t.tree, patterns: t.patterns, rt: t.rt, cache: t.cache, build: t.build, done: map[string]string{}, crates: map[string]*crate{}, adapters: t.adapters, hooks: t.hooks, settings: t.settings, srcDir: t.srcDir, extra: t.extra, planned: t.planned, printing: printing{needed: needFmt}, initTasks: t.initTasks, inlineBudget: t.inlineBudget}
}
