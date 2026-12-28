package main

import "fmt"

type point struct{ x, y int }

func counts() (n, m int) {
	inc := func() int { n++; return n * 10 }
	return n, inc()
}

func countsWithDefer() (n, m int) {
	defer func() { m++ }()
	inc := func() int { n++; return n * 10 }
	return n, inc()
}

func last() (m, n int) {
	inc := func() int { n++; return n * 10 }
	return inc(), n
}

func between() (a, n, b int) {
	inc := func() int { n++; return n * 10 }
	return inc(), n, inc()
}

func beforeAConstant() (n, m int, s string) {
	inc := func() int { n++; return n * 10 }
	return n, 7 + inc(), "constant"
}

func both() (n, m int) {
	set := func() int { n, m = 3, 4; return 5 }
	return n, m + set()
}

func inAnotherPlace() (n, m, k int) {
	set := func() int { n, m = 3, 4; return 5 }
	return m, n, set()
}

func twice() (n, m, k int) {
	inc := func() int { n++; return n * 10 }
	return n, inc(), inc()
}

func whole() (p point, n int) {
	move := func() int { p = point{1, 2}; p.y++; return p.y }
	return p, move()
}

func parenthesized() (p point, n int) {
	move := func() int { p.x = 9; return p.x }
	return (p), move()
}

func throughAPointer() (n int, p *int) {
	set := func() *int { n = 6; return &n }
	return n, set()
}

func (p *point) grow() int { p.x += 5; return p.x }

func byMethod() (p point, n int) {
	return p, p.grow()
}

func received() (n, m int) {
	numbers := make(chan int)
	go func() {
		n = 8
		numbers <- 80
	}()
	return n, <-numbers
}

func generic[T any](v T) (kept T, n int) {
	set := func() int { kept = v; return 1 }
	return kept, set()
}

func panics() (n, m int) {
	defer func() { recover() }()
	fail := func() int { n = 2; panic("fail") }
	return n, fail()
}

func inARange() (n, m int) {
	inc := func() int { n++; return n * 10 }
	for range func(yield func() bool) { yield() } {
		return n, inc()
	}
	return 0, 0
}

func ofTheLiteral() (n, m int) {
	inc := func() int { n++; return n * 10 }
	return func() (k, l int) {
		set := func() int { k = n + 1; return inc() }
		return k, set()
	}()
}

func outer() (n int) {
	inc := func() int { n++; return n * 10 }
	a, b := func() (int, int) { return n, inc() }()
	return a + b
}

func main() {
	fmt.Println(counts())
	fmt.Println(countsWithDefer())
	fmt.Println(last())
	fmt.Println(between())
	fmt.Println(beforeAConstant())
	fmt.Println(both())
	fmt.Println(inAnotherPlace())
	fmt.Println(twice())
	fmt.Println(whole())
	fmt.Println(parenthesized())
	n, p := throughAPointer()
	fmt.Println(n, *p)
	fmt.Println(byMethod())
	fmt.Println(received())
	fmt.Println(generic("kept"))
	fmt.Println(panics())
	fmt.Println(inARange())
	fmt.Println(ofTheLiteral())
	fmt.Println(outer())
}
