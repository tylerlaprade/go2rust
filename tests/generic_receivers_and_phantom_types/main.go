// A method may name its receiver's type parameters as it likes, or
// leave them blank; a defined type may leave a type parameter unused, a
// phantom-typed ID; and an integer type parameter sizes a make.
package main

import "fmt"

type Pair[K comparable, V any] struct {
	k K
	v V
}

func (p *Pair[A, B]) Key() A { return p.k }

func (p Pair[_, V]) Val() V { return p.v }

func (p *Pair[_, _]) Swap() { p.k, p.v = p.k, p.v }

type User struct{ name string }
type Order struct{ total int }

// ID is an int that remembers what it identifies.
type ID[T any] int

func (id ID[T]) Next() ID[T] { return id + 1 }

type Tag[_ any] string

func fill[T ~int | ~int64](n T) []T {
	s := make([]T, n, n+1)
	for i := range s {
		s[i] = T(i) * n
	}
	return s
}

func main() {
	p := &Pair[string, int]{"a", 1}
	p.Swap()
	fmt.Println(p.Key(), p.Val())

	u := ID[User](7)
	o := ID[Order](7)
	fmt.Println(u, o, u.Next(), u == ID[User](7), int(u) == int(o))
	seen := map[ID[User]]bool{u: true}
	fmt.Println(seen[7], seen[u.Next()])
	var t Tag[Order] = "paid"
	fmt.Println(t, len(t), Tag[User]("new") < Tag[User]("old"))

	fmt.Println(fill(4), fill(int64(2)))
}
