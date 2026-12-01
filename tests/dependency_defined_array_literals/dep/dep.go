package dep

import "fmt"

type Grid [2][2]int

type Row [3]int

type Point struct{ X, Y int }

type Path [2]Point

type Pair [2]Row

type Label struct{ S string }

func (l Label) String() string { return "<" + l.S + ">" }

type Labels [2]Label

func Sum(r Row) int { return r[0] + r[1] + r[2] }

func Identity() Grid { return Grid{{1, 0}, {0, 1}} }

func (r *Row) Bump() { r[0]++ }

func (g Grid) Trace() int { return g[0][0] + g[1][1] }

func Show(p Path) string { return fmt.Sprint(p) }
