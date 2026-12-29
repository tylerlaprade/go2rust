package main

import (
	"fmt"
	"sync"
)

type point struct{ x, y int }

func pair() (int, string) { return 4, "four" }

func work() {
	s := []int{1, 2}
	defer fmt.Println("deferred", s, len(s))
	defer fmt.Printf("%v %+v\n", point{1, 2}, &point{3, 4})
	s[0] = 9
	fmt.Println(pair())
	var wg sync.WaitGroup
	wg.Go(func() { fmt.Println("in a goroutine") })
	wg.Wait()
	done := make(chan bool)
	go fmt.Print("")
	go func() { defer close(done); fmt.Println("literal") }()
	<-done
	if false {
		fmt.Println()
	}
	fmt.Print("no line end")
	fmt.Println()
	fmt.Print("a", 1, 2, "b", 3, true, 1.5, "\n")
}

func main() {
	defer func() { fmt.Println("recovered", recover() != nil) }()
	work()
	var p *point
	fmt.Println(p, p.x)
}
