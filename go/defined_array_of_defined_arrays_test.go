package main

import (
	"strings"
	"testing"
)

// A defined array of another defined array type builds its typed cell
// literals as the cell's newtype, prints and compares through the cells'
// own Display and ==, and ranges over its cells by clone (#402).
func TestDefinedArrayOfDefinedArrays(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Point struct{ X int }

type Pair [2]Point

type Grid [2]Pair

type Row [3]int

type Board [2]Row

func main() {
	g := Grid{Pair{{1}, {2}}, Pair{{3}, {4}}}
	b := Board{Row{1, 2, 3}, {4, 5, 6}}
	fmt.Println(g, b, b == b)
	for _, r := range b {
		fmt.Println(r)
	}
}
`)
	for _, want := range []string{
		"Grid(Rc::new(RefCell::new(Some([Pair(Rc::new(RefCell::new(Some([",
		"Board(Rc::new(RefCell::new(Some([Row(Rc::new(RefCell::new(Some([1i64, 2i64, 3i64])))), Row(",
		"impl Display for Grid",
		"impl Display for Board",
		"impl PartialEq for Board",
	} {
		if !strings.Contains(rust, want) {
			t.Errorf("missing %q:\n%s", want, rust)
		}
	}
	if strings.Contains(rust, "format_slice(&g)") || strings.Contains(rust, ".iter().copied()") {
		t.Errorf("Grid prints through its Display, and Rows are not Copy:\n%s", rust)
	}
}
