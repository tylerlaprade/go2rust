package main

import "fmt"

type node struct{ n int }

func say(n int) int { fmt.Print(" say", n); return n }

func try(name string, f func()) {
	fmt.Print(name, ":")
	defer func() { fmt.Println(" ->", recover()) }()
	f()
}

func guard(f func()) {
	defer func() { fmt.Print(" [", recover(), "]") }()
	f()
}

func main() {
	var p *node
	b, t := 0, []int{1, 2, 3}
	reset := func() { fmt.Print(" ", b, t); b, t = 0, []int{1, 2, 3} }
	try("after the end", func() {
		defer reset()
		var keep func(int) bool
		for t[1] = range func(y func(int) bool) { keep = y; y(5) } {
		}
		guard(func() { keep(6) })
	})
	try("after the end, a variable", func() {
		defer reset()
		var keep func(int) bool
		for b = range func(y func(int) bool) { keep = y; y(5) } {
		}
		guard(func() { keep(6) })
	})
	try("after a break", func() {
		defer reset()
		for b, t[say(1)] = range func(y func(int, int) bool) { y(5, 6); y(7, 8) } {
			break
		}
	})
	try("target panics, yields again", func() {
		defer reset()
		for b, t[p.n+say(1)] = range func(y func(int, int) bool) { guard(func() { y(5, 6) }); guard(func() { y(7, 8) }) } {
			fmt.Print(" body")
		}
	})
	try("target panics once", func() {
		defer reset()
		q := &node{9}
		for b, t[q.n] = range func(y func(int, int) bool) { guard(func() { y(5, 6) }); q.n = 0; y(7, 8) } {
			fmt.Print(" body")
		}
	})
	try("map target", func() {
		var m map[int]int
		for m[1] = range func(y func(int) bool) { guard(func() { y(5) }); m = map[int]int{}; y(8) } {
			fmt.Print(" body ", m)
		}
	})
}
