// Command game_of_life prints a few generations of a small grid.
package main

import (
	"fmt"
	"strings"
)

// The grid is small enough to read in a terminal.
const (
	width  = 8
	height = 6 // rows, from the top
)

type Cell bool

type Grid [height][width]Cell

type Rule struct {
	Born, Survives uint16
}

// conway is the usual rule: born with 3 neighbors, survives with 2 or 3.
var conway = Rule{Born: 1 << 3, Survives: 1<<2 | 1<<3}

func (r Rule) Next(alive Cell, neighbors int) Cell {
	mask := r.Born
	if alive {
		mask = r.Survives
	}
	return mask&(1<<neighbors) != 0
}

func Parse(rows ...string) (g Grid) {
	for y, row := range rows {
		for x := range row {
			g[y][x] = row[x] == '#'
		}
	}
	return g
}

// Neighbors counts the live cells around x, y. The grid wraps at its edges.
func (g *Grid) Neighbors(x, y int) int {
	count := 0
	for dy := -1; dy <= 1; dy++ {
		for dx := -1; dx <= 1; dx++ {
			if dx == 0 && dy == 0 {
				continue // the cell itself
			}
			if g[(y+dy+height)%height][(x+dx+width)%width] {
				count++
			}
		}
	}
	return count
}

func (g *Grid) Step(rule Rule) Grid {
	var next Grid
	for y := range g {
		for x := range g[y] {
			next[y][x] = rule.Next(g[y][x], g.Neighbors(x, y))
		}
	}
	return next
}

func (g Grid) String() string {
	var b strings.Builder
	for _, row := range g {
		for _, cell := range row {
			if cell {
				b.WriteByte('#')
			} else {
				b.WriteByte('.')
			}
		}
		b.WriteByte('\n')
	}
	return b.String()
}

func (g *Grid) FirstAlive() (x, y int, ok bool) {
search:
	for y = 0; y < height; y++ {
		for x = 0; x < width; x++ {
			if g[y][x] {
				ok = true
				break search
			}
		}
	}
	return x, y, ok
}

func period(start Grid, limit int) (first, length int) {
	seen := map[Grid]int{}
	for turn, grid := 0, start; turn < limit; turn++ {
		if earlier, ok := seen[grid]; ok {
			return earlier, turn - earlier
		}
		seen[grid] = turn
		grid = grid.Step(conway)
	}
	return -1, 0
}

func main() {
	glider := Parse(
		".#",
		"..#",
		"###",
	)
	grid := glider
	for turn := 0; turn < 3; turn++ {
		fmt.Printf("turn %d\n%v", turn, grid)
		grid = grid.Step(conway)
	}
	fmt.Println(grid == glider)
	fmt.Println(grid.FirstAlive())
	fmt.Println(period(glider, 200))
	fmt.Println(period(Parse("....", ".###"), 10))
}
