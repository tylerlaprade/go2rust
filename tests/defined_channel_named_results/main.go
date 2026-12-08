package main

import "fmt"

type T chan uint64

func M(f uint64) (a, b T) {
	a = make(T, 10)
	b = make(T, 10)
	go func(a, b T, f uint64) {
		for {
			b <- f * <-a
		}
	}(a, b, f)
	return a, b
}

func N(f uint64) (in, out T) {
	in = make(T, 10)
	out = make(T, 10)
	go func(in, out T) {
		for v := range in {
			out <- v + f
		}
	}(in, out)
	return
}

func main() {
	in, out := M(3)
	in <- 5
	fmt.Println(<-out)
	i2, o2 := N(10)
	i2 <- 1
	fmt.Println(<-o2)
}
