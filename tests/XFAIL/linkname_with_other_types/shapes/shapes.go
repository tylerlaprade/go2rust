package shapes

type Named interface{ Name() string }

type sided interface {
	Named
	sides() int
}

type square struct{ name string }

func (s square) Name() string { return s.name }

func (s square) sides() int { return 4 }

type Counter struct {
	Count int
	Step  int
}

func newSided(name string) sided { return square{name} }

func advance(c *Counter, by int) *Counter {
	c.Count += c.Step * by
	return c
}

func lookup(names []string, name string) (sided, *Counter, bool) {
	for i, n := range names {
		if n == name {
			return square{n}, &Counter{Count: i, Step: 1}, true
		}
	}
	return nil, nil, false
}

type Handle uintptr

type Path string

func open(p Path, tags []string) (Handle, Path) { return Handle(len(p) + len(tags)), p + "!" }

func closeHandle(h uintptr) uintptr { return h + 1 }

var _ = []any{newSided, advance, lookup, open, closeHandle}
