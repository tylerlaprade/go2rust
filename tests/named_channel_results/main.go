package main

import "fmt"

type Stream chan uint64

func squares(n int) (out <-chan int, done chan struct{}) {
	ch := make(chan int, n)
	done = make(chan struct{})
	go func() {
		for i := 1; i <= n; i++ {
			ch <- i * i
		}
		close(ch)
		close(done)
	}()
	out = ch
	return
}

func pair() (in, out Stream) {
	in = make(Stream, 4)
	out = make(Stream, 4)
	go func() {
		for v := range in {
			out <- v * 10
		}
		close(out)
	}()
	return
}

func unset() (c chan string) {
	return
}

func main() {
	out, done := squares(4)
	sum := 0
	for v := range out {
		sum += v
	}
	<-done
	fmt.Println("sum", sum)

	in, res := pair()
	for i := uint64(1); i <= 3; i++ {
		in <- i
	}
	close(in)
	for v := range res {
		fmt.Print(v, " ")
	}
	fmt.Println()
	fmt.Println(unset() == nil)
}
