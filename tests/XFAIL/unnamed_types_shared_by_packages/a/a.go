package a

import "example/c"

var V any = struct{ X int }{1}

var Direct struct {
	X int
	S string `json:"s"`
}

var Hidden any = struct{ x int }{1}

var Many = []any{
	[]struct{ X int }{{1}},
	map[string]struct{ X int }{"k": {2}},
	&struct{ Y struct{ X int } }{struct{ X int }{3}},
	[2]struct{ X int }{{4}, {5}},
	make(chan struct{ X int }, 1),
	func(s struct{ X int }) struct{ Y int } { return struct{ Y int }{s.X * 10} },
	c.Box[struct{ X int }]{struct{ X int }{6}},
	struct{ c.T }{c.T{7}},
	&struct {
		*c.T
		X int
	}{&c.T{8}, 1},
	struct{ A, B any }{1, struct{ X int }{9}},
	struct{ c.Own }{c.Own{4}},
	struct {
		int
		X string
	}{1, "x"},
}

func Local() any {
	v := struct{ OnlyInBodies string }{"b"}
	return v
}

func Asks(v any) (int, bool) {
	s, ok := v.(interface {
		Twice() int
		Grow(int)
	})
	if !ok {
		return 0, false
	}
	s.Grow(1)
	return s.Twice(), true
}

var Asker any = func(v interface{ Twice() int }) int { return v.Twice() }

type Keep struct {
	F func(struct{ X int }) struct{ Y int }
	I interface{ Twice() int }
}

func Generic[E any](e E) any { return struct{ G E }{e} }
