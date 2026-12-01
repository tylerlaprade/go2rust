// Package dep makes structs that only main prints with %+v.
package dep

type point struct{ X, Y int }

type Box struct {
	Name string
	Any  any
}

func Make() any { return point{X: 1, Y: 2} }

func MakeBox() Box { return Box{Name: "b", Any: point{3, 4}} }
