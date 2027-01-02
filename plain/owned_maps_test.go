package plain

import (
	"go/importer"
	"go/types"
	"strings"
	"testing"
)

const ownedRecords = `package main
import "fmt"
type item struct { name string; count int }
func raise(i *item, n int) { i.count += n }
type box struct { items map[string]*item; total int }
func stock() map[string]*item { return map[string]*item{"a": {"a", 1}} }
type shelf struct { count int; below map[string]*shelf }
func newShelf() *shelf { return &shelf{below: map[string]*shelf{}} }
func loud() int { fmt.Println("loud"); return 1 }
`

func TestAMapOwnsItsRecords(t *testing.T) {
	for program, want := range map[string]string{
		`func main() { b := box{items: stock()}; if i, ok := b.items["a"]; ok { i.count++ }; fmt.Println(b.total) }`:                                                                                          `let mut b = Box { items: stock(), ..Default::default() }; if let Some(i) = b.items.get_mut("a") { i.count += 1;`,
		`func main() { all := stock(); all["a"].name += "!"; fmt.Println(all["a"].name) }`:                                                                                                                    `all.get_mut("a").unwrap().name += "!";`,
		`func main() { all := stock(); all["a"].count /= 2; fmt.Println(all["a"].count) }`:                                                                                                                    `all.get_mut("a").unwrap().count = all["a"].count / 2;`,
		`func main() { all := stock(); all["b"] = &item{"b", 2}; fmt.Println(len(all)) }`:                                                                                                                     `all.insert("b".to_string(), Item { name: "b".to_string(), count: 2 });`,
		`func use(s *shelf) { at := s; for _, k := range []string{"a"} { next, ok := at.below[k]; if !ok { break }; at = next }; fmt.Println(at.count); s.count++ }; func main() { s := newShelf(); use(s) }`: `let mut at = &*s;`,
		`func use(s *shelf) { at := s; for _, k := range []string{"a"} { next, ok := at.below[k]; if !ok { break }; at = next }; at.count++; fmt.Println(s.count) }; func main() { s := newShelf(); use(s) }`: `let mut at = &mut *s;`,
		`func main() { s := newShelf(); at := s; for _, k := range []string{"a"} { next := at.below[k]; if next == nil { break }; next.count++; at = next }; fmt.Println(at.count); fmt.Println(s.count) }`:   `let mut s = new_shelf(); let mut at = &mut s;`,
		`func use(s *shelf) { s.below["a"] = newShelf() }; func main() { s := newShelf(); use(s); fmt.Println(len(s.below)) }`:                                                                                `impl Drop for Shelf { fn drop(&mut self) { let mut rest: Vec<Shelf> = self.below.drain().map(|(_, shelf)| shelf).collect(); while let Some(mut shelf) = rest.pop() { rest.extend(shelf.below.drain().map(|(_, shelf)| shelf));`,
	} {
		out := Emit(checked(t, ownedRecords+program))
		if len(out.Refusals) > 0 {
			t.Errorf("%s: %v", program, out.Refusals)
			continue
		}
		if got := onOneLine(rendered(out)); !strings.Contains(got, want) {
			t.Errorf("%s should have %q:\n%s", program, want, got)
		}
	}
}

func TestAMapThatCantOwnItsRecordsIsRefused(t *testing.T) {
	const held, kept = "still in use while something else reaches the map", "also held, passed on or compared here"
	for program, want := range map[string]string{
		`func main() { all := stock(); i := all["a"]; i.count = 6; fmt.Println(i.count, all["a"].count) }`:        held,
		`func main() { all := stock(); i := all["a"]; i.count = 6; delete(all, "a"); fmt.Println(i.count) }`:      held,
		`func use(all map[string]*item) { if i, ok := all["a"]; ok { i.count++ } }; func main() { use(stock()) }`: "changed in a map that is only lent here",
		`func use(all map[string]*item) { for _, i := range all { i.count++ } }; func main() { use(stock()) }`:    "changed in a map that is only lent here",
		`func main() { all := stock(); raise(all["none"], loud()) }`:                                              "while a call works out another argument",
		`func main() { all := stock(); raise(all["a"], all["a"].count) }`:                                         "a call that also reads the map",
		`func main() { all := stock(); n := 0; for _, i := range all { n++; i.count = n } }`:                      "a loop that can stop early changes the records",
		`func main() { all := stock(); i := &item{}; all["b"] = i; i.count = 2; fmt.Println(len(all)) }`:          kept,
		`func main() { all := stock(); all["b"] = all["a"]; fmt.Println(len(all)) }`:                              kept,
		`func main() { b := box{total: 1}; fmt.Println(len(b.items), stock()["a"].count) }`:                       "made without its map",
		`func main() { s := newShelf(); s.below["s"] = s; fmt.Println(len(s.below)) }`:                            kept,
	} {
		out := Emit(checked(t, ownedRecords+program))
		found := false
		for _, r := range out.Refusals {
			found = found || strings.Contains(r.Reason, want)
		}
		if !found {
			t.Errorf("%s should be refused with %q: %v", program, want, out.Refusals)
		}
	}
}

func TestARecordInAnotherPackagesMapIsPublic(t *testing.T) {
	own := checked(t, `package store
type item struct { count int }
func Stock() map[string]*item { return map[string]*item{"a": {1}} }
`)
	program := checkedWith(t, types.Config{Importer: withPackage{importer.Default(), own.Types}}, "package main\nimport (\"fmt\"; \"store\")\nfunc main() { fmt.Println(len(store.Stock())) }\n")
	out := Emit(own, program)
	if len(out.Refusals) > 0 {
		t.Fatal(out.Refusals)
	}
	var text string
	for _, f := range out.Files {
		text += f.Rust
	}
	if !strings.Contains(text, "pub struct Item") {
		t.Errorf("the record's type is private:\n%s", text)
	}
}

func TestUnsafeOwnedMapLookupsAreRefused(t *testing.T) {
	const prelude = `package main
import "fmt"
type row struct{ n int; a [3]int }
func positive(n int) bool { return n > 0 }
func ready(p *row, ok bool) bool { return ok && positive(p.n) }
`
	for _, test := range []struct{ name, body string }{
		{"field as key", `m := map[int]*row{}; r := row{}; p := m[r.n]; if p == nil { p = &row{}; m[r.n] = p }; fmt.Println(len(m))`},
		{"conditional call", `m := map[int]*row{1:{}}; p := m[2]; if len(m) == 0 && positive(p.n) { fmt.Println(1) }; fmt.Println(2)`},
		{"nil added to nonempty map", `m := map[int]*row{1:{}}; p := m[2]; if p == nil { p = nil; m[2] = p }; fmt.Println(len(m), m[2] == nil)`},
		{"array keys", `m := map[int]*row{}; p := m[[1]int{1}[0]]; if p == nil { p = &row{}; m[[1]int{2}[0]] = p }; fmt.Println(m[1] != nil)`},
		{"field keys", `m := map[int]*row{}; p := m[row{1, [3]int{}}.n]; if p == nil { p = &row{}; m[row{2, [3]int{}}.n] = p }; fmt.Println(m[1] != nil)`},
		{"nil added", `m := map[int]*row{}; p := m[0]; if p == nil { p = nil; m[0] = p }; fmt.Println(len(m))`},
		{"nil in literal", `m := map[int]*row{1:nil}; _, ok := m[1]; fmt.Println(ok, m[1] == nil)`},
		{"constant length", `m := map[int]*row{}; p := m[2]; fmt.Println(len(p.a))`},
		{"conditional argument", `m := map[int]*row{}; fmt.Println(ready(m[2], false))`},
		{"conditional local", `m := map[int]*row{}; p := m[1]; if false && positive(p.n) { fmt.Println(1) }`},
	} {
		t.Run(test.name, func(t *testing.T) {
			out := Emit(checked(t, prelude+"func main() { "+test.body+" }"))
			if len(out.Refusals) == 0 {
				t.Errorf("the map is not safe to own here:\n%s", rendered(out))
			}
		})
	}
}

func TestOwnedMapTypeDeclarations(t *testing.T) {
	for _, definition := range []string{"type rows = map[int]*row", "type rows map[int]*row"} {
		for _, body := range []string{`m := rows{1:{3}}; fmt.Println(m[1].n)`, `fmt.Println(len(rows{}))`} {
			t.Run(definition+"/"+body, func(t *testing.T) {
				out := Emit(checked(t, `package main
import "fmt"
type row struct{ n int }
`+definition+`
func main() { `+body+` }`))
				if len(out.Refusals) == 0 || out.Refusals[0].Position.Line != 4 {
					t.Errorf("expected a refusal at the type declaration, got %v", out.Refusals)
				}
			})
		}
	}
}
