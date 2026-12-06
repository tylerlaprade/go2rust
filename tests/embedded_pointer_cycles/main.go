// Structs that embed each other through pointers: methods promote
// through the cycle as Go selects them, the shallowest first.
package main

import "fmt"

type A struct {
	Name string
	*B
}

type B struct {
	Val int
	*A
}

func (a *A) Hello() string { return "A:" + a.Name }

func (b *B) Value() int { return b.Val }

type Ring struct {
	ID int
	*Ring
}

func (r *Ring) Next() *Ring { return r.Ring }

func main() {
	a := &A{Name: "x", B: &B{Val: 3}}
	a.B.A = a
	fmt.Println(a.Hello(), a.Value(), a.B.A.Name, a.Val, a.B.Hello())
	r1 := &Ring{ID: 1}
	r2 := &Ring{ID: 2, Ring: r1}
	r1.Ring = r2
	fmt.Println(r1.Next().ID, r2.Next().ID, r1.Next().Next().ID)
}
