package c

type T struct{ N int }

func (t T) Twice() int   { return t.N * 2 }
func (t *T) Grow(by int) { t.N += by }

type Own struct{ N int }

func (o Own) Neg() int { return -o.N }

func Boxed() any { return struct{ Own }{Own{4}} }

type Box[E any] struct{ V E }

func Key[K comparable](m map[any]string, k K) string { return m[k] }
