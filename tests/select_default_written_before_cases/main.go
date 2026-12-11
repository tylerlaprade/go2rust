// A select's default clause is taken only when no case is ready,
// wherever it is written among the cases (Go's test/closedchan.go writes
// it first).
package main

import "fmt"

func tryRecv(c chan int) (int, bool, string) {
	select {
	default:
		return 0, false, "default"
	case x, ok := <-c:
		return x, ok, "received"
	}
}

func trySend(c chan int, v int) string {
	select {
	default:
		return "full"
	case c <- v:
		return "sent"
	}
}

func main() {
	c := make(chan int, 1)
	fmt.Println(tryRecv(c))
	fmt.Println(trySend(c, 7), trySend(c, 8))
	fmt.Println(tryRecv(c))
	close(c)
	fmt.Println(tryRecv(c))
	d, e := make(chan int, 2), make(chan int)
	d <- 1
	select {
	case <-e:
		fmt.Println("e")
	default:
		fmt.Println("default")
	case v := <-d:
		fmt.Println("d", v)
	}
}
