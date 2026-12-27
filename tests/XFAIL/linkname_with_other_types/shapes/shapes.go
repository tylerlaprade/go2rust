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

type Num int

type Entry struct {
	Key   Num
	Marks [2]Num
}

func total(byName map[string]Num, more ...Num) (Num, map[Num]string) {
	n := Num(0)
	for _, v := range byName {
		n += v
	}
	for i := range more {
		n += more[i]
		more[i] = 0
	}
	byName["total"] = n
	return n, map[Num]string{n: "total"}
}

func spread(nums []Num) int { return len(nums) }

func gather(nums ...Num) int { return len(nums) }

func feed(c chan Num, f func(Num) Num, e Entry) (<-chan Num, [2]Num) {
	c <- f(e.Key)
	return c, e.Marks
}

var _ = []any{newSided, advance, lookup, open, closeHandle, total, spread, gather, feed}
