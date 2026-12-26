package options

type Read struct {
	Strict   bool
	Resolver interface {
		FindName(name string) (int, error)
		FindNumber(number int) (string, error)
	}
}

func (o Read) Describe() string {
	if o.Resolver == nil {
		return "no resolver"
	}
	n, err := o.Resolver.FindName("one")
	if err != nil {
		return err.Error()
	}
	s, err := o.Resolver.FindNumber(n)
	if err != nil {
		return err.Error()
	}
	return s
}

type Pair struct {
	First, Second interface{ Label() string }
}

func (p Pair) Labels() string { return p.First.Label() + " " + p.Second.Label() }

type Boxed[T any] struct {
	Source interface{ Load() (T, bool) }
}

func (b Boxed[T]) Load() (T, bool) { return b.Source.Load() }

type Lengths []interface{ Len() int }

type Closers map[string]interface{ Close() string }

type Visit func(interface{ Accept() string }) string

type Queue chan interface{ Next() int }

func Total(ls Lengths) int {
	total := 0
	for _, l := range ls {
		total += l.Len()
	}
	return total
}

func CloseAll(cs Closers) string { return cs["door"].Close() }

func Visitor(prefix string) Visit {
	return func(v interface{ Accept() string }) string { return prefix + v.Accept() }
}

func NewQueue() Queue { return make(Queue, 1) }

func Drain(q Queue) int { return (<-q).Next() }
