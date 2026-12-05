package main

import (
	"context"
	"fmt"
	"io"
	"time"
)

// A select that sends on an unbuffered channel and a select that receives
// from it meet: a producer and a consumer that both watch a context, two
// goroutines that pass a ball back and forth, and io.Pipe, whose writer and
// reader select on its channels. Each select only tried its cases, so
// neither ever waited for the other, and the program never finished.

func produce(ctx context.Context, out chan<- int) {
	defer close(out)
	for i := 1; i <= 5; i++ {
		select {
		case out <- i:
		case <-ctx.Done():
			return
		}
	}
}

func player(name string, table chan int, done chan struct{}, hits *[]string) {
	for {
		select {
		case ball := <-table:
			*hits = append(*hits, fmt.Sprintf("%s:%d", name, ball))
			if ball == 6 {
				close(done)
				return
			}
			select {
			case table <- ball + 1:
			case <-done:
				return
			}
		case <-done:
			return
		}
	}
}

func main() {
	ctx, cancel := context.WithCancel(context.Background())
	defer cancel()
	ch := make(chan int)
	go produce(ctx, ch)
	sum := 0
	for loop := true; loop; {
		select {
		case v, ok := <-ch:
			if !ok {
				loop = false
				break
			}
			sum += v
		case <-time.After(5 * time.Second):
			fmt.Println("timed out")
			return
		}
	}
	fmt.Println("sum", sum)

	table := make(chan int)
	done := make(chan struct{})
	var pingHits, pongHits []string
	go player("ping", table, done, &pingHits)
	go player("pong", table, done, &pongHits)
	table <- 1
	<-done
	time.Sleep(10 * time.Millisecond)
	fmt.Println(len(pingHits)+len(pongHits) >= 6)

	pr, pw := io.Pipe()
	go func() {
		fmt.Fprint(pw, "through ")
		fmt.Fprint(pw, "a pipe")
		pw.Close()
	}()
	got, err := io.ReadAll(pr)
	fmt.Println(string(got), err)
}
