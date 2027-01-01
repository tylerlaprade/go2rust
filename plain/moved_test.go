package plain

import (
	"strings"
	"testing"
)

func TestALocalThatAReturnNamesLastIsMoved(t *testing.T) {
	const badge = `package main
import "fmt"
type badge struct { name string; n int }
type pin struct { n int; next *pin }
`
	for source, want := range map[string]string{
		`func give(b badge) badge { b.n++; return b }; func main() { fmt.Println(give(badge{"a", 1}).name) }`:                                                              "b.n += 1; b }",
		`func give(b badge) (badge, bool) { b.n++; return b, true }; func main() { b, ok := give(badge{"a", 1}); fmt.Println(b.name, ok) }`:                                "(b, true)",
		`func give(b badge, n int) (badge, int) { b.n++; return b, n }; func main() { b, n := give(badge{"a", 1}, 2); fmt.Println(b.name, n) }`:                            "(b, n)",
		`func give(s string) (string, int) { s += "b"; return s, 3 }; func main() { s, n := give("a"); fmt.Println(s, n) }`:                                                "(s, 3)",
		`func give(b badge) (badge, badge) { b.n++; return b, b }; func main() { b, c := give(badge{"a", 1}); b.n = 7; fmt.Println(b.n, c.n) }`:                            "(b.clone(), b)",
		`func give(b badge) (badge, int) { b.n++; return b, len(b.name) }; func main() { b, n := give(badge{"a", 1}); fmt.Println(b.name, n) }`:                            "(b.clone(), b.name.len() as isize)",
		`func give(b badge) (badge, string) { b.n++; return b, b.name }; func main() { b, s := give(badge{"a", 1}); fmt.Println(b.name, s) }`:                              "(b.clone(), b.name.clone())",
		`func give(n int) (badge, int) { b := badge{"a", n}; p := &b; q := p; q.n = 5; return b, 1 }; func main() { b, n := give(2); fmt.Println(b.n, n) }`:                "((*b).clone(), 1)",
		`func give(s string) (string, int) { s += "b"; for range s { return s, 3 }; return s, 4 }; func main() { s, n := give("a"); fmt.Println(s, n) }`:                   "(s.clone(), 3)",
		`func give(b badge) badge { switch b.name { case "a": return b }; b.n++; return badge{} }; func main() { fmt.Println(give(badge{"a", 1}).name) }`:                  "return b.clone()",
		`func give(n int) (*pin, bool) { p := &pin{n: n}; q := &pin{n, p}; q.n++; return q, true }; func main() { p, ok := give(1); r := p; r.n++; fmt.Println(p.n, ok) }`: "(q, true)",
	} {
		out := Emit(checked(t, badge+source))
		if len(out.Refusals) > 0 {
			t.Errorf("%s: %v", source, out.Refusals)
			continue
		}
		if text := onOneLine(rendered(out)); !strings.Contains(text, want) {
			t.Errorf("%s lacks %q:\n%s", source, want, text)
		}
	}
}

func TestALocalIsMovedWhereItIsLastUsed(t *testing.T) {
	const parts = `package main
import "fmt"
type badge struct { name string; n int }
type box struct { b badge; n int }
func taken(b badge) int { b.n += 100; b.name += "!"; return b.n + len(b.name) }
func both(b badge, n int) int { b.n += n; b.name += "?"; return b.n + len(b.name) }
func main() { b := badge{"a", 1}; b.n++; `
	for body, want := range map[string]string{
		`fmt.Println(taken(b)) }`:                                                       "taken(b)",
		`n := 4; fmt.Println(both(b, n)) }`:                                             "both(b, n)",
		`fmt.Println(both(b, b.n)) }`:                                                   "both(b.clone(), b.n)",
		`fmt.Println(taken(b)); fmt.Println(b.name) }`:                                  "taken(b.clone())",
		`for range 2 { fmt.Println(taken(b)) } }`:                                       "taken(b.clone())",
		`for i := 0; i < 2; i++ { c := b; c.n = i; fmt.Println(taken(c)) } }`:           "taken(c)",
		`l := []badge{}; l = append(l, b); l[0].n = 3; fmt.Println(l[0].n) }`:           "l.push(b);",
		`x := box{b, 2}; x.b.n = 3; fmt.Println(x.b.n, x.n) }`:                          "b, n: 2 }",
		`c := b; c.n = 3; fmt.Println(c.n) }`:                                           "let mut c = b;",
		`if b.n > 1 { fmt.Println(taken(b)) } else { fmt.Println(b.name) } }`:           "taken(b.clone())",
		`b = give(b); fmt.Println(b.n) }; func give(b badge) badge { b.n++; return b }`: "give(b.clone())",
		`defer fmt.Println(b.n); fmt.Println(taken(b)) }`:                               "",
	} {
		out := Emit(checked(t, parts+body))
		if len(out.Refusals) > 0 {
			if want != "" {
				t.Errorf("%s: %v", body, out.Refusals)
			}
			continue
		}
		if text := onOneLine(rendered(out)); !strings.Contains(text, want) {
			t.Errorf("%s lacks %q:\n%s", body, want, text)
		}
	}
}
