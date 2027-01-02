package gen

type Box[T any] struct{ V T }

func (b *Box[T]) Load() T { return b.V }

func (b *Box[T]) With(f func(T, ...T) error) []T { return nil }

type Empty[T any] struct{}

func (Empty[T]) Make() T { var z T; return z }

type Loader[T any] interface{ Load() T }

func Is[T any](v any) bool { _, ok := v.(Loader[T]); return ok }

func IsExactly[T any](v any) bool { _, ok := v.(T); return ok }
