package plain

import "testing"

func TestALocalThatLeavesWithItsReturn(t *testing.T) {
	const badge = "type badge struct{ name string; count int }\n"
	const use = "func main() { a := make(1); b := a; b.count++; fmt.Println(a.name, a.count) }\n"
	writesForms(t, map[string]expectedText{
		"it stays a plain value until then": {
			source: badge + use + `func make(n int) *badge { b := badge{"a", n}; b.count += 2; if n > 5 { return &b }; b.name = "c"; return &b }`,
			want:   []string{"return Rc::new(b);", "b.count"},
			not:    []string{"b.clone()", "let b = Rc::new("},
		},
		"a parameter by value leaves too": {
			source: badge + "func main() { a := own(badge{\"a\", 1}); b := a; b.count++; fmt.Println(a.name, a.count) }\n" + `func own(b badge) *badge { b.count++; return &b }`,
			want:   []string{"Rc::new(b"},
			not:    []string{"b.clone()"},
		},
		"another pointer to it was made before": {
			source: badge + use + `func make(n int) *badge { b := badge{"a", n}; p := &b; p.count++; return &b }`,
			want:   []string{"let b = Rc::new("},
		},
		"the same return reads it again": {
			source: badge + "func main() { a, n := make(1); b := a; b.count++; fmt.Println(a.name, a.count, n) }\n" + `func make(n int) (*badge, int) { b := badge{"a", n}; return &b, b.count }`,
			want:   []string{"let b = Rc::new("},
		},
	})
}
