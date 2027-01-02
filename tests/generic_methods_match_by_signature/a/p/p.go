package p

import "example/gen"

type T struct{ N int }

type Loads interface{ Load() T }

type LoadsShape interface{ Load() struct{ A int } }

type LoadsHidden interface{ Load() struct{ a int } }

type LoadsIface interface {
	Load() interface{ M(T) }
}

func Named() any { return &gen.Box[T]{V: T{1}} }

func Shape() any { return &gen.Box[struct{ A int }]{} }

func Hidden() any { return &gen.Box[struct{ a int }]{} }

func Iface() any { return &gen.Box[interface{ M(T) }]{} }

func Empty() any { return gen.Empty[T]{} }

func Nested() any { return &gen.Box[gen.Box[T]]{} }

func Is(v any) (r []bool) {
	_, ok := v.(Loads)
	r = append(r, ok)
	_, ok = v.(LoadsShape)
	r = append(r, ok)
	_, ok = v.(LoadsHidden)
	r = append(r, ok)
	_, ok = v.(LoadsIface)
	r = append(r, ok)
	_, ok = v.(interface{ Make() T })
	r = append(r, ok)
	_, ok = v.(interface{ Load() gen.Box[T] })
	r = append(r, ok)
	_, ok = v.(interface{ With(func(T, ...T) error) []T })
	r = append(r, ok)
	r = append(r, gen.Is[T](v), gen.Is[struct{ A int }](v), gen.IsExactly[gen.Empty[T]](v), gen.IsExactly[*gen.Box[T]](v))
	switch v.(type) {
	case gen.Empty[T], *gen.Box[T], *gen.Box[struct{ a int }]:
		r = append(r, true)
	default:
		r = append(r, false)
	}
	return r
}
