package geo

import "fmt"

type Point struct{ X, Y int }

func (p Point) String() string { return fmt.Sprintf("(%d,%d)", p.X, p.Y) }

type Tile struct {
	At    Point
	Layer int
}

type Segment [2]Point

func Neighbors(p Point) []Point {
	return []Point{{p.X + 1, p.Y}, {p.X, p.Y + 1}, {p.X - 1, p.Y}, {p.X, p.Y - 1}}
}
