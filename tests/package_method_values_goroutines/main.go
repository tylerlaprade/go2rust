// A package-level variable can hold a method value of a composite literal,
// var get = Foo{val: 1}.Get, of a generic type too: the method bound to its
// receiver, as a local method value is.
package main

import (
	"fmt"
	"sync"
)

type Foo struct{ val int }

func (f Foo) Get() int { return f.val * 10 }

type Gen[T any] struct{ val T }

func (g Gen[T]) Get() T { return g.val }

var pkgGet = Foo{val: 1}.Get
var genGet = Gen[string]{val: "x"}.Get

func main() {
	local := Foo{val: 2}.Get
	g := Gen[int]{val: 3}.Get
	fmt.Println(pkgGet(), local(), genGet(), g())
	fs := []func() int{Foo{4}.Get, Foo{5}.Get}
	fmt.Println(fs[0](), fs[1]())

	var wg sync.WaitGroup
	got := make([]int, 2)
	for i := range 2 {
		wg.Add(1)
		go func() {
			defer wg.Done()
			got[i] = pkgGet() + i
		}()
	}
	wg.Wait()
	fmt.Println(got, genGet())
}
