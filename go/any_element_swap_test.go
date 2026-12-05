package main

import (
	"strings"
	"testing"
)

// s[i], s[j] = s[j], s[i] for a []any stores each temporary into an element
// that holds the box itself; the temporary was a cell holding a copy of the
// box, which didn't build.
func TestAnySliceElementSwapTemporariesAreBoxes(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func main() {
	xs := []any{1, "two", 3.0}
	xs[0], xs[2] = xs[2], xs[0]
	fmt.Println(xs)
}
`)
	start := strings.Index(rust, "let __tmp_0 = ")
	if start < 0 {
		t.Fatalf("expected a parallel assignment:\n%s", rust)
	}
	tmp := rust[start:]
	tmp = tmp[:strings.Index(tmp, "\n")]
	if strings.HasPrefix(tmp, "let __tmp_0 = Rc::new(RefCell::new(") || !strings.Contains(tmp, "go_any_clone(") {
		t.Fatalf("the temporary should be a copy of the box, not a cell:\n%s", tmp)
	}
}
