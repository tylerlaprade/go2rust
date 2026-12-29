package main

import "fmt"

var kept *int
var last func() string

func literal() (n int, get func() int) {
	return 7, func() int { return n }
}

func pair() (int, func()) { return 8, func() {} }

func called() (n int, get func()) {
	kept = &n
	return pair()
}

func address() (n int, at *int) {
	return 9, &n
}

func one() (n int) {
	kept = &n
	return 10
}

func swapped() (a, b int, sum func() int) {
	a, b = 1, 2
	return b, a, func() int { return a*10 + b }
}

func own() (n int, get func() int) {
	n = 3
	return n, func() int { n++; return n }
}

type wide interface{ Size() int }

type box struct{ size int }

func (b *box) Size() int { return b.size }

func boxes() (*box, int) { return &box{12}, 13 }

func converted() (w wide, n int) {
	last = func() string { return fmt.Sprint(w.Size(), n) }
	return boxes()
}

func early(stop bool) (n int, get func() int) {
	get = func() int { return n }
	if stop {
		return 14, get
	}
	for i := range 3 {
		if i == 2 {
			return i, get
		}
	}
	return
}

func panics() (n int) {
	kept = &n
	return 1 / *kept
}

func inALiteral() func() int {
	n, get := func() (n int, get func() int) {
		return 15, func() int { return n + 1 }
	}()
	return func() int { return n*100 + get() }
}

func unnamed() (_ int, n int, get func() int) {
	return 16, 17, func() int { return n }
}

func each(yield func(int) bool) {
	for i := 0; yield(i); i++ {
	}
}

func ranged() (n int, get func() int) {
	for i := range each {
		if i == 4 {
			return i, func() int { return n }
		}
	}
	return
}

type counter struct{ n int }

func (c counter) next() (after counter, get func() counter) {
	return counter{c.n + 1}, func() counter { return after }
}

func main() {
	n, get := literal()
	fmt.Println(n, get())
	n, _ = called()
	fmt.Println(n, *kept)
	n, at := address()
	fmt.Println(n, *at)
	n = one()
	*kept++
	fmt.Println(n, *kept)
	a, b, sum := swapped()
	fmt.Println(a, b, sum())
	n, get = own()
	fmt.Println(n, get(), get())
	w, n := converted()
	fmt.Println(w.Size(), n, last())
	n, get = early(true)
	fmt.Println(n, get())
	n, get = early(false)
	fmt.Println(n, get())
	func() {
		defer func() { fmt.Println(recover(), *kept) }()
		panics()
	}()
	fmt.Println(inALiteral()())
	_, n, get = unnamed()
	fmt.Println(n, get())
	n, get = ranged()
	fmt.Println(n, get())
	c, again := counter{1}.next()
	fmt.Println(c, again())
}
