package plain

import (
	"strings"
	"testing"
)

const tiles = `package main
import "fmt"
type tile struct { n int; seen bool }
type floor struct { tiles []tile }
func (f *floor) at(i int) *tile { return &f.tiles[i] }
`

func TestPointersIntoOtherRecords(t *testing.T) {
	for source, wants := range map[string][]string{
		`func main() { f := floor{[]tile{{1, false}}}; c := f.at(0); c.seen = true; fmt.Println(f.tiles[0].seen, c.n) }`:                                                                                                                                           {"fn at(&self, i: isize) -> &Tile", "&self.tiles[i as usize]", "let c = f.at(0);", "c.seen.set(true)", "seen: Cell<bool>"},
		`func (f *floor) all() []*tile { var found []*tile; for i := range f.tiles { found = append(found, &f.tiles[i]) }; return found }; func main() { f := floor{[]tile{{1, false}}}; for _, c := range f.all() { c.seen = true }; fmt.Println(f.at(0).seen) }`: {"fn all(&self) -> Vec<&Tile>", "found.push(&self.tiles[", "for c in f.all()"},
		`func main() { f := floor{[]tile{{1, false}, {2, false}}}; a, b := f.at(0), f.at(1); a.seen = true; fmt.Println(a == b, b.seen) }`:                                                                                                                         {"std::ptr::eq(a, b)"},
		`func (f *floor) find(n int) *tile { for i := range f.tiles { if f.tiles[i].n == n { return &f.tiles[i] } }; return nil }; func main() { f := floor{[]tile{{1, false}}}; if c := f.find(1); c != nil { c.seen = true }; fmt.Println(f.at(0).seen) }`:       {"fn find(&self, n: isize) -> Option<&Tile>", "return Some(&self.tiles[", "if let Some(c) = f.find(1)"},
		`type room struct { t tile }; func see(t *tile) { fmt.Println(t.seen) }; func main() { x := room{}; p := &x.t; q := p; q.seen = true; x.t.seen = true; see(q) }`:                                                                                           {"let p = &x.t;", "let q = p;", "x.t.seen.set(true)", "see(q)"},
		`func main() { f := floor{[]tile{{1, false}}}; c := f.at(0); was := *c; c.seen = true; fmt.Println(was.seen, c.seen) }`:                                                                                                                                    {"let was = c.clone()"},
	} {
		out := Emit(checked(t, tiles+source))
		if len(out.Refusals) > 0 {
			t.Errorf("%s: %v", source, out.Refusals)
			continue
		}
		rust := rendered(out)
		for _, want := range wants {
			if !strings.Contains(rust, want) {
				t.Errorf("%s lacks %q:\n%s", source, want, rust)
			}
		}
	}
}

func TestPointersIntoOtherRecordsThatRustWouldNotAllow(t *testing.T) {
	const changed = "a record is changed while a pointer to something inside it is kept"
	for source, want := range map[string]string{
		`func main() { f := floor{[]tile{{1, false}}}; c := f.at(0); f.tiles = nil; c.seen = true; fmt.Println(c.seen) }`:                                                                                               changed,
		`func main() { f := floor{[]tile{{1, false}}}; c := f.at(0); f.tiles[0] = tile{2, true}; fmt.Println(c.n) }`:                                                                                                    changed,
		`func (f *floor) grow() { f.tiles = append(f.tiles, tile{}) }; func main() { f := floor{[]tile{{1, false}}}; c := f.at(0); f.grow(); fmt.Println(c.n) }`:                                                        changed,
		`type room struct { t tile }; func see(t *tile) { fmt.Println(t.seen) }; func main() { x := room{}; p := &x.t; x.t.seen = true; see(p) }`:                                                                       changed,
		`type box struct { c *tile }; func main() { f := floor{[]tile{{1, false}}}; b := box{f.at(0)}; fmt.Println(b.c.n) }`:                                                                                            "the address of something inside a record is kept in another",
		`func main() { var c *tile; { f := floor{[]tile{{1, false}}}; c = f.at(0) }; fmt.Println(c.n) }`:                                                                                                                "a pointer outlives the record it leads into",
		`func first() *tile { f := floor{[]tile{{1, false}}}; return f.at(0) }; func main() { fmt.Println(first().n) }`:                                                                                                 "a function returns the address of something inside a record it wasn't lent, or was lent several",
		`func pick(a, b *floor, one bool) *tile { if one { return &a.tiles[0] }; return &b.tiles[0] }; func main() { f, g := floor{[]tile{{1, false}}}, floor{[]tile{{2, false}}}; fmt.Println(pick(&f, &g, true).n) }`: "a function returns the address of something inside a record it wasn't lent, or was lent several",
	} {
		out := Emit(checked(t, tiles+source))
		found := false
		for _, refusal := range out.Refusals {
			found = found || strings.Contains(refusal.String(), want)
		}
		if !found {
			t.Errorf("%s is not refused for %q: %v", source, want, out.Refusals)
		}
	}
}
