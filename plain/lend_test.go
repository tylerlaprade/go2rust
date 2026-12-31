package plain

import (
	"strings"
	"testing"
)

const badge = `package main
import "fmt"
type badge struct { name string; count int }
func rename(b *badge, name string) { b.name = name }
func show(b *badge) { fmt.Println(b.name, b.count) }
func both(a, b *badge) { a.count = b.count }
func (b *badge) bump() int { b.count++; return b.count }
func (b *badge) title() string { b.count++; return b.name }
func (b *badge) size() int { return b.count }
`

func TestRecordsAreLentToCalls(t *testing.T) {
	for source, wants := range map[string][]string{
		`func main() { b := badge{"a", 1}; rename(&b, "b"); show(&b); fmt.Println(b.bump(), b.size()) }`: {"fn rename(b: &mut Badge", "fn show(b: &Badge)", "fn bump(&mut self)", "fn size(&self)", "let mut b = Badge", "rename(&mut b, ", "show(&b)"},
		`func newBadge() *badge { b := badge{"a", 1}; return &b }
func main() { b := newBadge(); b.bump(); show(b) }`: {"fn new_badge() -> Badge", "let mut b = new_badge()", "show(&b)"},
		`func main() { b := &badge{"a", 1}; c := *b; show(b); show(&c) }`: {"let b = Badge", "b.clone()", "show(&c)"},
		`func (b *badge) twice() { b.bump(); b.bump() }
func main() { b := badge{"a", 1}; b.twice() }`: {"fn twice(&mut self)", "let mut b = Badge"},
		`func main() { b := &badge{"a", 1}; before := *b; b.bump(); show(&before) }`: {"let before = b.clone()"},
		`func reset(b *badge) { *b = badge{} }
func main() { b := badge{"a", 1}; reset(&b); show(&b) }`: {"*b = ", "reset(&mut b)"},
		`func set(b *badge) { (*b).count = 1; ((*b)).count++ }
func main() { b := badge{"a", 1}; set((&b)); show(&b) }`: {"fn set(b: &mut Badge)", "set(&mut b)"},
		`func take(a int, b *badge, c int) { b.count = a + c }
func main() { b := badge{"a", 1}; take(b.bump(), &b, b.count); show(&b) }`: {"let value1 = b.bump();", "let value2 = b.count;", "take(value1, &mut b, value2)"},
		`func (b *badge) grow(by int) int { b.count += by; return b.count }
func main() { b := badge{"a", 1}; fmt.Println("now", b.grow(b.bump())); n := b.grow(b.bump()); fmt.Println(n) }`: {"let value1 = b.bump();", "\nprintln!(\"now {}\", b.grow(value1))", "let n = b.grow(value2)"},
		`func main() { b := badge{"a", 1}; rename(&b, b.name) }`: {"let value1 = b.name.clone();", "rename(&mut b, value1)"},
		`func (b *badge) Into(by int) int { b.count += by; return b.count }
func (b *badge) TryInto() int { return b.count }
func main() { b := badge{"a", 1}; fmt.Println(b.Into(b.count)); fmt.Println(b.TryInto()) }`: {"let value1 = b.count;", "Badge::into(&mut b, value1)", "Badge::try_into(&b)"},
		`func (b badge) Clone() badge { return badge{b.name + "'", 0} }
func (b badge) loud() string { b.name += "!"; return b.name }
func main() { b := &badge{"a", 1}; fmt.Println(b.loud(), b.name) }`: {"Clone::clone(&b).loud()"},
		`func (b *badge) wide(by int) int { return b.count + by }
func main() { b := badge{"a", 1}; fmt.Println(b.wide(b.bump())) }`: {"let value1 = b.bump();", "b.wide(value1)"},
		`func was(b *badge, old badge) int { b.count = 5; return old.count }
func main() { b := badge{"a", 1}; fmt.Println(was(&b, b)) }`: {"fn was(b: &mut Badge, old: &Badge)", "let value1 = b.clone();", "was(&mut b, &value1)"},
	} {
		out := Emit(checked(t, badge+source))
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

func TestRecordPointersThatAreKept(t *testing.T) {
	for source, want := range map[string]string{
		`func main() { b := badge{}; both(&b, &b) }`:                                                                          "lent the same record twice",
		`func main() { b := badge{}; fmt.Println(b.name, b.bump()) }`:                                                         "another part changes",
		`func main() { b := badge{}; s := "x" + b.name + b.title(); fmt.Println(s) }`:                                         "another part changes",
		`func main() { b := badge{}; b.name += b.title(); show(&b) }`:                                                         "another part changes",
		`func at() int { return 0 }; func main() { all := []badge{{"a", 1}}; rename(&all[at()], all[0].name) }`:               "found by a call",
		`func main() { all := []badge{{"a", 1}}; b := badge{}; swap(&b, &all[b.count]) }; func swap(a, b *badge) { *a = *b }`: "found by reading another record",
		`func main() { b := badge{}; p := &b; b.count = 5; show(p) }`:                                                         "it uses &",
		`func main() { p := &badge{}; q := p; q.count = 5; show(p) }`:                                                         "no rule covers the type",
		`func main() { p := &badge{}; p = &badge{"b", 1}; show(p) }`:                                                          "no rule covers the type",
		`func main() { p := &badge{}; fmt.Println(p == p) }`:                                                                  "no rule covers the type",
		`func main() { var p *badge; fmt.Println(p == nil) }`:                                                                 "no rule covers the type",
		`func main() { show(nil) }`:                                                                                           "no rule covers the type",
		`func main() { all := []*badge{{"a", 1}}; show(all[0]) }`:                                                             "no rule covers the type",
		`type box struct { b *badge }; func main() { x := box{&badge{}}; show(x.b) }`:                                         "it uses &",
		`func keep(b *badge) *badge { return b }; func main() { b := badge{}; show(keep(&b)) }`:                               "no rule covers the type",
		`func main() { f := (*badge).bump; b := badge{}; fmt.Println(f(&b)) }`:                                                "no rule covers",
		`func main() { *newBadge() = badge{} }; func newBadge() *badge { return &badge{} }`:                                   "isn't a variable",
		`func main() { b := badge{}; f := b.bump; fmt.Println(f()) }`:                                                         "no rule covers",
	} {
		out := Emit(checked(t, badge+source))
		found := false
		for _, r := range out.Refusals {
			found = found || strings.Contains(r.Reason, want)
		}
		if !found {
			t.Errorf("%s should be refused with %q: %v", source, want, out.Refusals)
		}
	}
}
