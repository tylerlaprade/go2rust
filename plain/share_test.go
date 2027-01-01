package plain

import (
	"go/types"
	"slices"
	"strings"
	"testing"

	"golang.org/x/tools/go/packages"
)

func sharedNames(p *packages.Package) map[string][]string {
	l := planLending([]*packages.Package{p})
	s := &sharer{l, l.planSharing([]*packages.Package{p}), p.TypesInfo}
	found := map[string][]string{}
	say := func(what string, v *types.Var) {
		if !slices.Contains(found[what], v.Name()) {
			found[what] = append(found[what], v.Name())
		}
	}
	for id, obj := range p.TypesInfo.Defs {
		v, ok := obj.(*types.Var)
		if !ok || id.Name == "_" {
			continue
		}
		if s.holdsPointers(v.Type()) {
			say(map[pointerForm]string{unsettled: "unsettled", lentForm: "lent", borrowedForm: "borrowed", countedForm: "counted"}[s.form(v)], v)
		}
		for what, set := range map[string]map[*types.Var]bool{"absent": s.absent, "holder": s.holders, "cell": s.cells, "looping": s.looping} {
			if set[v] {
				say(what, v)
			}
		}
	}
	for _, names := range found {
		slices.Sort(names)
	}
	return found
}

func TestHowEachPointerIsHeld(t *testing.T) {
	const cell = `package main
type cell struct { row int; visited bool; parent *cell }
type board struct { rows [][]cell; start cell }
`
	for source, wants := range map[string]string{
		`func main() { x := cell{}; p := &x; q := p; x.row = 5; println(q.row) }`:                                                   "absent: parent; cell: row; counted: p parent q; holder: x",
		`func main() { p := &cell{}; q := p; *q = cell{}; println(p.row) }`:                                                         "absent: parent; cell: parent row visited; counted: p parent q; looping: parent",
		`func see(c *cell) int { return c.row }; func main() { x := cell{}; p := &x; println(see(p)) }`:                             "absent: parent; counted: p parent; holder: x; lent: c",
		`func see(c *cell) int { return c.row }; func main() { p := &cell{1, true, nil}; q := &cell{2, true, p}; println(see(q)) }`: "absent: parent; counted: p parent q; lent: c",
		`func near(b *board) []*cell { var all []*cell; all = append(all, &b.rows[0][1]); return all }
func main() { b := board{}; for _, c := range near(&b) { c.visited = true } }`: "absent: parent; borrowed: all c; cell: visited; counted: parent",
		`func near(b *board) []*cell { return []*cell{&b.rows[0][1]} }
func main() { b := board{}; at := &cell{}; for _, c := range near(&b) { c.parent = at } }`: "absent: parent; borrowed: c; cell: parent; counted: at parent",
		`func main() { b := &board{}; c := b; b.start.row = 1; println(c.start.row) }`:                                                                 "absent: parent; cell: row; counted: b c parent",
		`func main() { b := board{}; at := &b.start; at = &cell{}; println(at.row) }`:                                                                  "absent: parent; counted: parent; unsettled: at",
		`func main() { b := board{}; at := &cell{}; at.parent = &b.start }`:                                                                            "absent: parent; cell: parent; counted: at; looping: parent; unsettled: parent",
		`func find(n int) *cell { if n > 0 { return &cell{} }; return nil }; func main() { c := find(1); d := &cell{}; if c != d { println(d.row) } }`: "absent: c parent; counted: c d parent",
		`func last(c *cell) *cell { for c.parent != nil { c = c.parent }; return c }; func main() { println(last(&cell{}).row) }`:                      "absent: c parent; counted: c parent",
	} {
		var said []string
		for what, names := range sharedNames(checked(t, cell+source)) {
			said = append(said, what+": "+strings.Join(names, " "))
		}
		slices.Sort(said)
		if got := strings.Join(said, "; "); got != wants {
			t.Errorf("%s:\n got %s\nwant %s", source, got, wants)
		}
	}
}
