package q

type hidden int

type Q struct{ a int }

type I interface {
	Pub(Q) hidden
	priv(...Q)
}

func Hidden() any { return struct{ a hidden }{} }

type Box[T any] struct{ v T }

func Boxed() []any { return []any{Box[hidden]{}, Box[struct{ a, _ int }]{}, Box[*Q]{}} }

type Alias = Q
type lower = Q
type Emb = Box[struct {
	Alias
	lower
	Q
}]
