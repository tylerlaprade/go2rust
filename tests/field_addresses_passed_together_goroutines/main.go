// In a program with goroutines: two fields of one struct passed by
// address in one call, sum(&z.a, &z.b), each read the struct's cell to take
// the field's, and the second read waited on the first. Each address is
// now taken with the struct's cell let go at once, also when the receiver
// is one of the fields itself.
package main

import (
	"fmt"
	"sync"
)

type Int struct{ v int }

type R struct{ a, b Int }

func sum(x, y *Int) int { return x.v + y.v }

func (z *Int) addBoth(x, y *Int) *Int {
	z.v = x.v + y.v
	return z
}

func (z *R) norm() int {
	return sum(&z.a, &z.b)
}

func main() {
	r := &R{Int{1}, Int{2}}
	var wg sync.WaitGroup
	wg.Add(1)
	go func() {
		defer wg.Done()
		fmt.Println(r.norm(), sum(&r.a, &r.b))
	}()
	wg.Wait()
	var t Int
	t.addBoth(&r.a, &r.b)
	fmt.Println(t.v)
	r.a.addBoth(&r.a, &r.b)
	fmt.Println(r.a.v, r.norm())
}
