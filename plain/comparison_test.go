package plain

import (
	"slices"
	"strings"
	"testing"
)

func TestACaseComparesAsAnyComparison(t *testing.T) {
	const more = "func more(n int) int { return n + 1 }\n"
	writesForms(t, map[string]expectedText{
		"a case compares text with borrowed text": {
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
		"a body that is fallen into is the same both times": {
			source: more + `func main() { n, m := 1, map[int]int{}; switch n { case 1: fmt.Println("one"); fallthrough; case 2: m[n] += more(n) }; fmt.Println(m[1]) }`,
			want:   []string{"let value2 = ", "if n == 1", "if n == 2"}, not: []string{"let tag", "key3"},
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
