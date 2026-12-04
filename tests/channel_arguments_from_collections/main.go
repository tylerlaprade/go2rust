package main

import "fmt"

type hub struct {
	in  chan int
	all []chan int
}

func drain(c <-chan int) int {
	sum := 0
	for v := range c {
		sum += v
	}
	return sum
}

func fill(c chan<- int, n int) {
	for i := 1; i <= n; i++ {
		c <- i
	}
	close(c)
}

type sink struct{ total int }

func (s *sink) eat(c <-chan int) { s.total += <-c }

func first(c <-chan int) int { return <-c }

func mergeAll(cs ...<-chan int) int {
	sum := 0
	for _, c := range cs {
		sum += <-c
	}
	return sum
}

var global = make(chan int, 4)

func main() {
	take := func(c <-chan int) int { return <-c }
	chans := []chan int{make(chan int, 4), make(chan int, 4), make(chan int, 4)}
	for i, c := range chans {
		fill(c, i+1)
	}
	for _, c := range chans[:1] {
		fmt.Println("range", drain(c))
	}
	fmt.Println("index", drain(chans[1]), take(chans[2]))
	m := map[string]chan int{"x": make(chan int, 1)}
	m["x"] <- 5
	fmt.Println("map", take(m["x"]))
	h := hub{in: make(chan int, 1), all: chans}
	h.in <- 6
	fmt.Println("field", take(h.in))
	hp := &h
	hp.in <- 7
	fmt.Println("ptr field", take(hp.in), drain(hp.all[2]))
	cc := make(chan chan int, 1)
	inner := make(chan int, 1)
	inner <- 8
	cc <- inner
	fmt.Println("recv", take(<-cc))
	arr := [2]chan int{make(chan int, 1), make(chan int, 1)}
	arr[1] <- 9
	fmt.Println("array", take(arr[1]))
	done := make(chan int)
	for _, c := range []chan int{make(chan int, 1)} {
		go fill(c, 3)
		go func() { done <- drain(c) }()
	}
	fmt.Println("go", <-done)
	vs := []chan int{make(chan int, 1), make(chan int, 1)}
	vs[0] <- 10
	vs[1] <- 20
	var sk sink
	for _, c := range vs[:1] {
		sk.eat(c)
	}
	sk.eat(vs[1])
	fmt.Println("method", sk.total)
	ro := []<-chan int{}
	for _, c := range vs {
		c <- 1
		ro = append(ro, c)
	}
	fmt.Println("variadic", mergeAll(ro...))
	global <- 40
	global <- 50
	global <- 55
	fmt.Println("global", take(global), mergeAll(global), first(global))
	cm := map[int]chan int{1: make(chan int, 4)}
	cm[1] <- 60
	for k, c := range cm {
		c <- 61
		fmt.Println("map range", k, take(c), first(c), len(c))
	}
	var mc chan int
	for _, mc = range cm {
	}
	mc <- 62
	m["x"] <- 63
	fmt.Println("map assign", <-mc, first(m["x"]))
	cm[1] <- 70
	fmt.Println("map variadic", mergeAll(cm[1]))
	local := make(chan int, 1)
	local <- 80
	fmt.Println("local variadic", mergeAll(local), len(local))
	vs[0] <- 2
	vs[1] <- 3
	for _, c := range vs[:1] {
		fmt.Println("variadic2", mergeAll(c, vs[1]))
	}
}
