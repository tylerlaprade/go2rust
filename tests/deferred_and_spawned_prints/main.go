package main

import (
	"runtime"
	"unsafe"
)

type number int
type text string
type flag bool
type ratio float64
type plane complex128
type list []int
type table map[string]int
type pipe chan int
type action func()
type word uintptr
type ref *int
type raw unsafe.Pointer
type shape interface{ area() int }

func pair() (uintptr, number) { return 5, 6 }
func one() uintptr             { return 7 }

func generic[T any](v T) {
	defer println("generic", v)
	defer print(v, "\n")
	println(v)
}

func isNew(p *int) bool { return p != nil }

func kinds[T ~int | ~uintptr | ~string](v T) {
	defer println("kinds", v)
	println(v)
}

func main() {
	defer println()
	defer println(uintptr(12), one())
	defer print(uintptr(1)<<63, " ", word(4), "\n")
	defer println(number(1), text("t"), flag(true), ratio(1.5), plane(1+2i))
	defer println(list(nil) == nil, len(list{1}), table(nil), pipe(nil), action(nil))
	defer println(ref(nil), raw(nil), unsafe.Pointer(nil), shape(nil), any(nil))
	defer println(1, 'a', 2.5, "s", true, 1<<40, uint8(3), int8(-3), float32(0.5), complex64(1))
	defer println(pair())
	x := uintptr(9)
	defer println(x)
	defer println(number(1), number(2) > 1, isNew(new(int)))
	defer func() { println("inner", x) }()
	x++
	println(x, uintptr(12), word(3), number(2))
	generic(uintptr(8))
	generic(number(3))
	generic("g")
	kinds(uintptr(2))
	kinds(word(3))
	kinds(text("k"))
	go println("went", x, number(4), word(5))
	for runtime.NumGoroutine() > 1 {
		runtime.Gosched()
	}
	go print(uintptr(6), "\n")
	for runtime.NumGoroutine() > 1 {
		runtime.Gosched()
	}
	for _, u := range []uintptr{1, 2} {
		defer println(u)
	}
	m := map[uintptr]uintptr{1: 2}
	defer delete(m, 1)
	defer func(u uintptr, us ...uintptr) { println(u, len(us), us[0]) }(m[1], x, 3)
	c := make(chan uintptr, 1)
	defer func() { println(<-c, recover().(uintptr)) }()
	defer func(f func(uintptr)) { f(4) }(func(u uintptr) { c <- u })
	defer panic(uintptr(11))
}
