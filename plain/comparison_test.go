package plain

import "testing"

func TestACaseComparesAsAnyComparison(t *testing.T) {
	const badge = "type badge struct{ name string; count int; next *badge }\n"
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
	})
}
