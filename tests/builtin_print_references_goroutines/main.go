// print and println give a map, channel or func value as its address, 0x0
// when nil, a slice as [len/cap] and its address, and an interface as
// (type,data), (0x0,0x0) when nil, as Go's runtime does.
package main

import "sync"

type T struct{ a int }

type I interface{ M() }

func (T) M() {}

func main() {
	var p *T
	var f func()
	var m map[string]int
	var c chan int
	var s []int
	var e error
	var i I
	var a any
	println(f, m, c, s, e, i, a, p == nil)
	println((chan int)(nil), []int(nil), (map[string]int)(nil), (func())(nil), interface{}(nil), byte(255))
	s2 := make([]int, 2, 5)
	print(len(s2), " ", cap(s2), " ", s2 != nil, "\n")
	q := &T{1}
	g := func() {}
	i = T{}
	println(q == nil, g == nil, i != nil)
	defer println("deferred", f, m, s[:0])

	var wg sync.WaitGroup
	wg.Add(1)
	go func() {
		defer wg.Done()
		println("goroutine", c, m)
	}()
	wg.Wait()
}
