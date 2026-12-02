package main

import (
	"strings"
	"testing"
)

// A row appended to a defined [][]string is the row's own slice, as the
// type's literal writes it (#588), and g[1] = append(g[1], 4) of a defined
// [2][]int reads and writes the array inside the newtype (#589).
func TestAppendToADefinedCollectionOfSlices(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

type rows [][]string

type grid [2][]int

func main() {
	r := rows{{"a"}}
	r = append(r, []string{"b"})
	var g grid
	g[1] = append(g[1], 4)
	_, _ = r, g
}
`)
	if strings.Contains(rust, "__values.push(Rc::new(RefCell::new(Some(") {
		t.Fatalf("the appended row should be the row's slice, not a handle to it:\n%s", rust)
	}
	if strings.Contains(rust, "(*g.borrow().as_ref().unwrap())[__append_idx]") {
		t.Fatalf("g[1] should be read from the array inside grid:\n%s", rust)
	}
	if !strings.Contains(rust, "(*{ let __named_array = (*g.borrow().as_ref().unwrap()).0.clone(); __named_array }.borrow().as_ref().unwrap())[__append_idx]") {
		t.Fatalf("g[1] should be read through grid's array handle:\n%s", rust)
	}
}
