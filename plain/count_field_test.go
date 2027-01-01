package plain

import (
	"strings"
	"testing"
)

func TestALoopCountsUpToAFieldThatStays(t *testing.T) {
	const grid = `package main
import "fmt"
type grid struct { rows uint8; seen int }
func (g *grid) grow() { g.rows++ }
func (g *grid) see() { g.seen++ }
func (g *grid) width() uint8 { return g.rows }
`
	const loop = "for row in 0..g.rows {"
	for body, want := range map[string]string{
		`func main() { g := grid{rows: 3}; for row := uint8(0); row < g.rows; row++ { fmt.Println(row) } }`:                                           "for",
		`func main() { g := grid{rows: 3}; for row := uint8(0); row < g.rows; row++ { g.seen = int(row); fmt.Println(g.seen, g.width()) } }`:          "for",
		`func main() { g := grid{rows: 3}; for row := uint8(0); row < g.rows; row++ { fmt.Println(row); if row == 1 { g.rows = 2 } } }`:               "while",
		`func main() { g := grid{rows: 3}; for row := uint8(0); row < g.rows; row++ { fmt.Println(row); if row == 1 { g.rows-- } } }`:                 "while",
		`func main() { g := grid{rows: 3}; for row := uint8(0); row < g.rows; row++ { fmt.Println(row); if row == 1 { g = grid{} } } }`:               "while",
		`func main() { g := grid{rows: 3}; for row := uint8(0); row < g.rows; row++ { fmt.Println(row); if row == 1 { g.grow() } } }`:                 "while",
		`func main() { g := &grid{rows: 3}; h := g; for row := uint8(0); row < g.rows; row++ { fmt.Println(row); if row == 1 { h.rows = 2 } } }`:      "while",
		`func main() { g := &grid{rows: 3}; h := g; for row := uint8(0); row < g.rows; row++ { fmt.Println(row); if row == 1 { h.grow() } } }`:        "while",
		`func main() { g := &grid{rows: 3}; h := g; for row := uint8(0); row < g.rows; row++ { fmt.Println(row); if row == 1 { *h = grid{} } } }`:     "while",
		`func main() { g := grid{rows: 3}; for row := uint8(0); row < g.rows; row++ { fmt.Println(row); if row == 1 { p := &g; p.rows = 2 } } }`:      "while",
		`func show(g *grid) { for row := uint8(0); row < g.rows; row++ { g.see(); fmt.Println(row) } }; func main() { g := grid{rows: 3}; show(&g) }`: "while",
		`func show(g *grid) { for row := uint8(0); row < g.rows; row++ { fmt.Println(row, g.seen) } }; func main() { g := grid{rows: 3}; show(&g) }`:  "for",
		`func main() { g := grid{rows: 3}; for row := uint8(0); row < g.rows; row++ { h := g; h.seen = 4; fmt.Println(row, h.seen) } }`:               "for",
	} {
		out := Emit(checked(t, grid+body))
		if len(out.Refusals) > 0 {
			t.Errorf("%s is refused: %v", body, out.Refusals)
			continue
		}
		got, rust := "while", rendered(out)
		if strings.Contains(rust, loop) {
			got = "for"
		}
		if got != want {
			t.Errorf("%s is written as %s, not %s: %s", body, got, want, rust)
		}
	}
}
