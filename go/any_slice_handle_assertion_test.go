package main

import (
	"strings"
	"testing"
)

// TestAnySliceElementMapAssertionIsTheHandle checks that a map asserted out
// of a []any element, as the target of a write, is the handle the element
// holds rather than a copy of the map (#429).
func TestAnySliceElementMapAssertionIsTheHandle(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func main() {
	s := []any{map[string]int{}}
	s[0].(map[string]int)["k"] = 3
	fmt.Println(len(s[0].(map[string]int)))
}
`)
	if strings.Contains(rust, "let __value = (*__handle.borrow()).clone().unwrap_or_default(); __value }") {
		t.Fatalf("the asserted map should be the element's handle, not a copy:\n%s", rust)
	}
	if !strings.Contains(rust, "any_val.downcast_ref::<Rc<RefCell<Option<BTreeMap<String, Rc<RefCell<Option<i64>>>>>>>>()") {
		t.Fatalf("the element should be downcast to the map's handle:\n%s", rust)
	}
}
