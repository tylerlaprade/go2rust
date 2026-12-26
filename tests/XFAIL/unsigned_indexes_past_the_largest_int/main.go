package main

import "fmt"

type small uint8
type big uint64
type table [4]int
type list []int
type text string

type unsigned interface {
	~uint8 | ~uint16 | ~uint32 | ~uint64 | ~uint | ~uintptr
}

func try(name string, f func()) {
	defer func() {
		r := recover()
		fmt.Printf("%s: %v\n", name, r)
		fmt.Printf("\t%#v\n", r)
	}()
	f()
	fmt.Println(name, "finished")
}

//go:noinline
func hide[T any](v T) T { return v }

func at[I unsigned, E any](s []E, i I) E { return s[i] }

func put[I unsigned, E any](s []E, i I, v E) { s[i] = v }

func cut[I unsigned, E any](s []E, lo, hi I) []E { return s[lo:hi] }

func cutMax[I unsigned, E any](s []E, lo, hi, max I) []E { return s[lo:hi:max] }

func byteAt[I unsigned, S ~string | ~[]byte](s S, i I) byte { return s[i] }

func every[I unsigned](name string, i I) {
	s := []int{1, 2, 3}
	a := [3]int{1, 2, 3}
	n := table{1, 2, 3, 4}
	p := &a
	t := "héy"
	l := list{1, 2, 3}
	x := text("abc")
	try(name+" slice", func() { fmt.Println(s[i]) })
	try(name+" array", func() { fmt.Println(a[i]) })
	try(name+" named array", func() { fmt.Println(n[i]) })
	try(name+" array pointer", func() { fmt.Println(p[i]) })
	try(name+" string", func() { fmt.Println(t[i]) })
	try(name+" named slice", func() { fmt.Println(l[i]) })
	try(name+" named string", func() { fmt.Println(x[i]) })
	try(name+" store", func() { s[i] = 7 })
	try(name+" array store", func() { a[i] += 7 })
	try(name+" pointer store", func() { p[i]++ })
	try(name+" address", func() { fmt.Println(*&s[i]) })
	try(name+" array address", func() { fmt.Println(*&a[i]) })
	try(name+" low", func() { fmt.Println(s[i:]) })
	try(name+" high", func() { fmt.Println(s[:i]) })
	try(name+" both", func() { fmt.Println(s[i:i]) })
	try(name+" low past high", func() { fmt.Println(s[i:1]) })
	try(name+" max", func() { fmt.Println(s[:1:i]) })
	try(name+" high of max", func() { fmt.Println(s[:i:2]) })
	try(name+" low of max", func() { fmt.Println(s[i:1:2]) })
	try(name+" array low", func() { fmt.Println(a[i:]) })
	try(name+" array high", func() { fmt.Println(a[:i]) })
	try(name+" array max", func() { fmt.Println(p[:1:i]) })
	try(name+" string low", func() { fmt.Println(t[i:]) })
	try(name+" string high", func() { fmt.Println(t[:i]) })
	try(name+" string low past high", func() { fmt.Println(t[i:1]) })
	try(name+" nested", func() { fmt.Println([][]int{s}[i-i][i]) })
	try(name+" generic", func() { fmt.Println(at(s, i)) })
	try(name+" generic store", func() { put(s, i, 1) })
	try(name+" generic slice", func() { fmt.Println(cut(s, i, i)) })
	try(name+" generic max", func() { fmt.Println(cutMax(s, 0, 1, i)) })
	try(name+" generic bytes", func() { fmt.Println(byteAt(t, i), byteAt([]byte(t), i)) })
	try(name+" two at once", func() { s[0], s[i] = 5, 6 })
	fmt.Println(s, a, n, l)
}

func main() {
	top := uint64(1) << 63
	every("uint64", hide(top))
	every("uint", hide(uint(top)+5))
	every("uintptr", hide(^uintptr(0)))
	every("named", hide(big(top)))
	every("uint8", hide(uint8(200)))
	every("named uint8", hide(small(3)))
	every("uint32", hide(^uint32(0)))
	every("inside", hide(uint16(1)))

	s := make([]int, 3)
	m := hide(-1)
	i8 := hide(int8(-5))
	i32 := hide(int32(9))
	try("int", func() { fmt.Println(s[m]) })
	try("int8", func() { fmt.Println(s[i8]) })
	try("int32", func() { fmt.Println(s[i32:]) })
	try("mixed", func() { fmt.Println(s[hide(uint8(2)):hide(1)]) })
	try("mixed the other way", func() { fmt.Println(s[hide(2):hide(uint8(1))]) })
	try("make", func() { fmt.Println(len(make([]int, hide(top)))) })
	try("make with a capacity", func() { fmt.Println(len(make([]int, 1, hide(top)))) })
}
