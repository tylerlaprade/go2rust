package shape

import "math"

type Polar = struct {
	R     float64
	Theta float64
}

type Entry = struct {
	Name string
	Hits int
}

func FromXY(x, y float64) Polar {
	return Polar{R: math.Hypot(x, y), Theta: math.Atan2(y, x)}
}

func Top() []Entry {
	return []Entry{{Name: "a", Hits: 3}, {Name: "b", Hits: 1}}
}
