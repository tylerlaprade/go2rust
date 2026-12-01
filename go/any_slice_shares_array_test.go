package main

import (
	"strings"
	"testing"
)

// t := l[:2] of a []any shares l's array, as a GoSlice header does without
// its elements being Clone, and an append copies the elements with
// go_any_try_clone only when it needs a new array (#581).
func TestAnySliceSharesItsArray(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

func main() {
	l := []any{1, 2, 3}
	s := l[:2]
	s[0] = 9
	s = append(s, 4)
	_ = s
}
`)
	if strings.Contains(rust, "__v.iter().map(|__e| go_any_clone(__e.as_ref())).collect::<Vec<_>>()") {
		t.Fatalf("l[:2] should share l's elements, not copy them:\n%s", rust)
	}
	if !strings.Contains(rust, ".push_copying_with(__append_value, |__go_elem| go_any_try_clone(__go_elem.as_ref()))") {
		t.Fatalf("the append should copy with go_any_try_clone when it grows:\n%s", rust)
	}
}
