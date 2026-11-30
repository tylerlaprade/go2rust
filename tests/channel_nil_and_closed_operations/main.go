// Sending on a closed channel panics, and so does closing a nil or closed
// channel. A send or a receive on the nil channel blocks forever, and a
// select never picks its case (#495).
package main

import "fmt"

func trySend(ch chan int) (err any) {
	defer func() { err = recover() }()
	ch <- 1
	return nil
}

func tryClose(ch chan int) (err any) {
	defer func() { err = recover() }()
	close(ch)
	return nil
}

func trySelectSend(ch chan int) (err any) {
	defer func() { err = recover() }()
	select {
	case ch <- 2:
		fmt.Println("sent")
	default:
		fmt.Println("not ready")
	}
	return nil
}

func main() {
	ch := make(chan int, 1)
	ch <- 5
	close(ch)
	fmt.Println(trySend(ch))
	fmt.Println(tryClose(ch))
	v, ok := <-ch
	fmt.Println(v, ok)
	v, ok = <-ch
	fmt.Println(v, ok)
	fmt.Println(trySelectSend(ch))

	var nilCh chan int
	fmt.Println(tryClose(nilCh))
	fmt.Println(trySelectSend(nilCh))
	select {
	case got := <-nilCh:
		fmt.Println("received", got)
	default:
		fmt.Println("nil receive not ready")
	}
	started := make(chan bool)
	go func() {
		started <- true
		nilCh <- 1
		fmt.Println("never sent")
	}()
	go func() {
		<-nilCh
		fmt.Println("never received")
	}()
	<-started
	fmt.Println("done")
}
