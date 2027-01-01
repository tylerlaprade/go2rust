package plain

import "testing"

func TestFieldsThatRustReadsOtherwise(t *testing.T) {
	writesForms(t, map[string]expectedText{
		"text leaves a record that is unlinked when dropped as a copy": {
			source: `type node struct{ name string; next *node }
func main() { n := node{name: "a"}; s := n.name + "!"; fmt.Println(s) }`,
			want: []string{`n.name.clone() + "!"`},
		},
		"a field named as Rust's drop or crate": {
			source: `type gate struct{ drop int; crate int }
func main() { g := &gate{1, 2}; all := []*gate{g}; all[0].drop++; g.crate++; fmt.Println(g.drop, g.crate) }`,
			want: []string{"drop_", "crate_"},
		},
	})
}
