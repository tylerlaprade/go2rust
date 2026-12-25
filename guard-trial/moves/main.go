package main

import (
	"fmt"
	"os"
	"runtime"
	"strconv"
	"sync"
)

func move() {
	for range 3 {
		runtime.Gosched()
	}
}

func once(i int) (got int) {
	defer func() {
		move()
		got = recover().(int)
		move()
	}()
	move()
	panic(i)
}

func replaced(i int) (got int) {
	defer func() {
		got = recover().(int)
		move()
	}()
	defer func() {
		move()
		panic(i + 1)
	}()
	panic(i)
}

func nested(i int) (got int) {
	defer func() {
		func() {
			defer func() { move(); recover(); move() }()
			panic("inner")
		}()
		got = recover().(int)
		move()
	}()
	panic(i)
}

func main() {
	n, _ := strconv.Atoi(os.Args[1])
	var group sync.WaitGroup
	var mu sync.Mutex
	wrong := 0
	for g := range 16 {
		group.Go(func() {
			bad := 0
			for i := range n {
				v := g*n + i
				if once(v) != v {
					bad++
				}
				if replaced(v) != v+1 {
					bad++
				}
				if nested(v) != v {
					bad++
				}
			}
			mu.Lock()
			wrong += bad
			mu.Unlock()
		})
	}
	group.Wait()
	fmt.Println("wrong:", wrong)
}
