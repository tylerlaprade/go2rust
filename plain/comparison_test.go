package plain

import (
	"slices"
	"strings"
	"testing"
)

func TestACaseComparesAsAnyComparison(t *testing.T) {
	const badge = "type badge struct{ name string; count int; next *badge }\n"
	const more = "func more(n int) int { return n + 1 }\n"
	writesForms(t, map[string]expectedText{
		"a case compares a pointer with nil": {
			source: badge + `func find(all []*badge) *badge { if len(all) > 0 { return all[0] }; return nil }
func main() { b := &badge{}; b.count++; switch find([]*badge{b}) { case nil: fmt.Println("none"); default: fmt.Println("some") } }`,
			want: []string{"is_none()"}, not: []string{"&None", "== None"},
		},
		"a case compares the pointers, not what they point to": {
			source: badge + `func main() { a, b := &badge{}, &badge{}; both := []*badge{a, b}; both[0].count++; both[1].count++; switch a { case b: fmt.Println("same"); default: fmt.Println("two") } }`,
			want:   []string{"Rc::ptr_eq("}, not: []string{"a == b"},
		},
		"a case compares text with borrowed text": {
			source: `func main() { all := []string{"a", "b"}; want := all[1]; for _, x := range all { switch x { case want: fmt.Println(x) } } }`,
			want:   []string{"if x.as_str() == want.as_str()"}, not: []string{"== &"},
		},
		"a switch works its value out once": {
			source: `type dice struct { faces []int; at int }
func (d *dice) roll() int { d.at++; return d.faces[d.at-1] }
func main() { d := dice{faces: []int{6, 5, 1}}; switch (d.roll()) { case 6: fmt.Println("six"); fallthrough; case 5: fmt.Println("five"); default: fmt.Println("low") }; fmt.Println(d.at) }`,
			want: []string{"= d.roll();", "if tag1 == 6 ", "if tag1 == 5 "}, not: []string{"d.roll() =="},
		},
		"a switch on text in a list keeps its own copy": {
			source: `func main() { words := []string{"stop", "go"}; first, second := "go", "stop"; for i := range words { switch words[i] { case first: fmt.Println("first"); case second: fmt.Println("second") } } }`,
			want:   []string{"= item1.clone();", "if tag2 == first ", "if tag2 == second "}, not: []string{"item1 =="},
		},
		"a body that is fallen into is the same both times": {
			source: `type badge struct{ name string; count int }
func (b *badge) bump() int { b.count++; b.name += "!"; return b.count }
func main() { b, n, m := badge{"a", 1}, 1, map[string]int{}; switch n { case 1: fmt.Println("one"); fallthrough; case 2: m[b.name] = b.bump() }; fmt.Println(m["a"], m["a!"]) }`,
			want: []string{"= b.bump();"}, not: []string{"b.name.clone(), b.bump()"},
		},
		"a case compares borrowed text with text": {
			source: `func main() { all := []string{"a", "b"}; want := all[1]; for _, x := range all { switch want { case x: fmt.Println(x) } } }`,
			want:   []string{"if want.as_str() == x.as_str()"}, not: []string{"let tag"},
		},
		"a tag is worked out before a case that calls the program": {
			source: more + `func main() { n := 1; switch n { case more(n): fmt.Println("same"); default: fmt.Println("two") } }`,
			want:   []string{"let tag1 = n;", "if tag1 == more(n)"},
		},
		"a length is worked out once for several cases": {
			source: more + `func main() { all := []string{"a"}; switch len(all) { case more(0), more(1): fmt.Println("few") } }`,
			want:   []string{"let tag1 = all.len() as isize;", "tag1 == more(0) || tag1 == more(1)"},
		},
		"a body that is fallen into names its values the same both times": {
			source: more + `func main() { n, m := 1, map[int]int{}; switch n { case 1: fmt.Println("one"); fallthrough; case 2: m[n] += more(n) }; fmt.Println(m[1]) }`,
			want:   []string{"let value1 = ", "let key2 = ", "if n == 1", "if n == 2"}, not: []string{"let tag", "value4"},
		},
	})
}

func TestACaseComparesAnErrorWithNil(t *testing.T) {
	out := Emit(checked(t, `package main
import ("errors"; "fmt")
func check(n int) error { if n > 1 { return errors.New("big") }; return nil }
func main() { for n := range 3 { err := check(n); switch err { case nil: fmt.Println("none"); default: fmt.Println("some") } } }`))
	if len(out.Refusals) > 0 || !strings.Contains(rendered(out), "if err.is_none() {") {
		t.Errorf("%v\n%s", out.Refusals, rendered(out))
	}
}

func TestACaseComparesTwoErrors(t *testing.T) {
	out := Emit(checked(t, `package main
import ("errors"; "fmt")
var big = errors.New("big")
func check(n int) error { if n > 1 { return big }; return nil }
func main() { switch check(2) { case big: fmt.Println("big"); default: fmt.Println("some") } }`))
	if !slices.ContainsFunc(out.Refusals, func(r Refusal) bool { return strings.Contains(r.Reason, "comparing two non-nil errors") }) {
		t.Errorf("should be refused: %v", out.Refusals)
	}
}
