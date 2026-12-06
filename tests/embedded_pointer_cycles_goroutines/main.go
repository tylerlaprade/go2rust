// Structs that embed each other through pointers, their promoted
// methods called from goroutines.
package main

import (
	"fmt"
	"sync"
)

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
	r1 := &Ring{ID: 1}
	r2 := &Ring{ID: 2, Ring: r1}
	r1.Ring = r2
	out := make([]string, 3)
	var wg sync.WaitGroup
	wg.Add(3)
	go func() {
		defer wg.Done()
		out[0] = fmt.Sprint(a.Hello(), a.Value(), a.B.A.Name)
	}()
	go func() {
		defer wg.Done()
		out[1] = fmt.Sprint(a.Val, a.B.Hello())
	}()
	go func() {
		defer wg.Done()
		out[2] = fmt.Sprint(r1.Next().ID, r2.Next().ID, r1.Next().Next().ID)
	}()
	wg.Wait()
	fmt.Println(out)
}
