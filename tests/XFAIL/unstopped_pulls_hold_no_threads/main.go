// A sequence pulled with iter.Pull runs as a coroutine: a goroutine
// that runs only when its caller hands over, so thirty thousand
// sequences pulled once and never stopped wait as goroutines do, and a
// sequence can pull another inside it. Each sequence's yield and its
// caller take turns: the values come in order.
package main

import (
	"fmt"
	"iter"
)

func from(start int) iter.Seq[int] {
	return func(yield func(int) bool) {
		for i := start; ; i++ {
			if !yield(i) {
				return
			}
		}
	}
}

// evens pulls from another sequence inside its own.
func evens() iter.Seq[int] {
	return func(yield func(int) bool) {
		next, stop := iter.Pull(from(0))
		defer stop()
		for {
			v, _ := next()
			if v%2 == 0 && !yield(v) {
				return
			}
		}
	}
}

func main() {
	sum := 0
	var nexts []func() (int, bool)
	for i := 0; i < 30000; i++ {
		next, _ := iter.Pull(from(i))
		v, _ := next()
		sum += v
		nexts = append(nexts, next)
	}
	fmt.Println("first values:", sum)
	sum = 0
	for _, next := range nexts {
		v, ok := next()
		if !ok {
			panic("ended early")
		}
		sum += v
	}
	fmt.Println("second values:", sum)

	next, stop := iter.Pull(evens())
	for i := 0; i < 5; i++ {
		v, _ := next()
		fmt.Print(v, " ")
	}
	fmt.Println()
	stop()
	_, ok := next()
	fmt.Println("after stop:", ok)
}
