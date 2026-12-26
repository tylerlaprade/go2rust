package main

import (
	"fmt"
	"runtime"
	"time"
)

type resource struct {
	id  int
	buf [128]byte
}

func (r *resource) name() string { return fmt.Sprint(r.id) }

type named interface{ name() string }

const count = 100

func collected(ran chan int) bool {
	seen := 0
	for range 20 {
		runtime.GC()
		time.Sleep(2 * time.Millisecond)
		for len(ran) > 0 {
			<-ran
			seen++
		}
	}
	return seen > count/2
}

//go:noinline
func finalizeWithACapture(ran chan int) {
	for i := range count {
		r := &resource{id: i}
		runtime.SetFinalizer(r, func(*resource) { ran <- i })
	}
}

//go:noinline
func watched(i int, ran chan int) *resource {
	r := &resource{id: i}
	runtime.SetFinalizer(r, func(r *resource) { ran <- r.id })
	return r
}

//go:noinline
func keepFunctionsBesideResources(ran chan int) (kept []func() int) {
	for i := range count {
		r := watched(i, ran)
		kept = append(kept, func() int { return i })
		runtime.KeepAlive(r)
	}
	return kept
}

//go:noinline
func deleteFromAMap(ran chan int) map[int]*resource {
	m := map[int]*resource{}
	for i := range count {
		m[i] = watched(i, ran)
	}
	for i := range count {
		delete(m, i)
	}
	return m
}

//go:noinline
func clearAMap(ran chan int) map[named]named {
	m := map[named]named{}
	for i := range count {
		m[watched(i, ran)] = &resource{id: i}
	}
	clear(m)
	return m
}

//go:noinline
func passThroughAChannel(ran chan int) chan *resource {
	c := make(chan *resource, count)
	for i := range count {
		c <- watched(i, ran)
	}
	for range count {
		<-c
	}
	return c
}

//go:noinline
func callMethodValues(ran chan int) (total int) {
	for i := range count {
		f := watched(i, ran).name
		total += len(f())
	}
	return total
}

func main() {
	ran := make(chan int, count)
	finalizeWithACapture(ran)
	fmt.Println("a finalizer that captures:", collected(ran))

	functions := keepFunctionsBesideResources(ran)
	fmt.Println("functions beside resources:", collected(ran), functions[count-1]())

	m := deleteFromAMap(ran)
	fmt.Println("deleted from a map:", collected(ran), len(m))

	n := clearAMap(ran)
	fmt.Println("cleared from a map:", collected(ran), len(n))

	c := passThroughAChannel(ran)
	fmt.Println("received from a channel:", collected(ran), len(c))

	total := callMethodValues(ran)
	fmt.Println("method values:", collected(ran), total)
}
