package plain

import "testing"

func TestASwapChangesTheListItself(t *testing.T) {
	writesForms(t, map[string]expectedText{
		"two items change places in the list itself": {
			source: `type shelf struct{ all []int }
func (h *shelf) swap() { h.all[0], h.all[1] = h.all[1], h.all[0] }
func main() { h := shelf{[]int{1, 2}}; h.swap(); rows := [][]string{{"a", "b"}}; rows[0][0], rows[0][1] = rows[0][1], rows[0][0]; fmt.Println(h.all[0], rows[0][0]) }`,
			want: []string{"self.all[0] =", "self.all[1] =", "rows[0][0] =", "rows[0][1] ="}, not: []string{"let mut all1", "let mut value1"},
		},
	})
}

func TestAListThatASwapMayReplaceIsRefused(t *testing.T) {
	out := Emit(checked(t, `package main
import "fmt"
type grid struct{ rows [][]int; at int }
func (g *grid) swap() { g.rows[g.at][0], g.rows[g.at][1] = g.rows[g.at][1], g.rows[g.at][0] }
func main() { g := grid{rows: [][]int{{1, 2}}}; g.swap(); fmt.Println(g.rows[0][0]) }`))
	refusedOnce(t, out, "a list or map is passed, copied or kept")
}
