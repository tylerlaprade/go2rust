package main

import (
	"strings"
	"testing"
)

// row[i] = v and row[i] *= v for row the value of a range over a [][]int
// write through a copy of row's header, which shares the grid's elements.
func TestRangeRowWritesReachTheGrid(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func main() {
	grid := [][]int{{1, 2}, {3, 4}}
	for _, row := range grid {
		row[0] = 7
		row[1] *= 10
	}
	fmt.Println(grid)
}
`)
	for _, want := range []string{
		"(*RefCell::new(Some(row.clone())).borrow_mut().as_mut().unwrap())[__idx] = __rhs;",
		"let __seq_holder = RefCell::new(Some(row.clone())); let mut __seq_guard = __seq_holder.borrow_mut();",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("expected %q in:\n%s", want, rust)
		}
	}
}
