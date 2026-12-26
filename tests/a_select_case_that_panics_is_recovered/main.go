package main

import "fmt"

type node struct{ n int }

func attempt(name string, run func()) {
	defer func() { fmt.Println(name, recover()) }()
	run()
	fmt.Println(name, "finished")
}

func main() {
	var missing *node
	zero := 0
	numbers := make(chan int, 4)
	words := make(chan string, 4)
	var never chan string
	attempt("send", func() {
		select {
		case numbers <- 1:
			fmt.Println(missing.n)
		default:
		}
	})
	attempt("receive", func() {
		select {
		case n := <-numbers:
			fmt.Println(n / zero)
		default:
		}
	})
	attempt("one of two", func() {
		words <- "ready"
		select {
		case n := <-numbers:
			fmt.Println("number", n)
		case word := <-words:
			panic(word)
		}
	})
	attempt("default", func() {
		select {
		case n := <-numbers:
			fmt.Println("number", n)
		default:
			panic("nothing to receive")
		}
	})
	attempt("closed", func() {
		done := make(chan int)
		close(done)
		select {
		case done <- 1:
		case never <- "nobody waits":
		}
	})
	total := 0
	for i := range 200 {
		attempt("again", func() {
			select {
			case numbers <- i:
				total += <-numbers
				if i%50 != 0 {
					return
				}
				panic(i)
			case word := <-never:
				fmt.Println(word)
			}
		})
	}
	fmt.Println(total, len(numbers), len(words))
}
