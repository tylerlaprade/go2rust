package main

import "fmt"

func note() { fmt.Println("deferred") }

func pair(n int) (int, int) { return n, n + 1 }

func fromACall() (r1, r2 int) {
	defer note()
	return pair(3)
}

func fromTwoCalls() (r2, r1 int) {
	defer note()
	return first(pair(5)), first(pair(7))
}

func first(a, b int) int { return a*10 + b }

func namedForACall() (n, inc1 int) {
	defer note()
	inc := func() int { n++; return n * 10 }
	return n, inc()
}

func namedForACallWithoutDefer() (n, inc1 int) {
	inc := func() int { n++; return n * 10 }
	return n, inc()
}

func inARange() (r1, r2 int) {
	for range func(yield func() bool) { yield() } {
		return pair(9)
	}
	return 0, 0
}

func parameters(r1, r2 int) (a, b int) {
	defer note()
	return pair(11)
}

func swapped() (r1, r2 int) {
	defer note()
	r1, r2 = 1, 2
	return r2, r1
}

func main() {
	fmt.Println(fromACall())
	fmt.Println(fromTwoCalls())
	fmt.Println(namedForACall())
	fmt.Println(namedForACallWithoutDefer())
	fmt.Println(inARange())
	fmt.Println(parameters(1, 2))
	fmt.Println(swapped())
}
