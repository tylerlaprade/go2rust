package main

import "fmt"

// A method called on an interface held in a struct field runs with the
// field free: the handler it holds calls the same field again.
type Handler interface{ Handle(msg string) }

type Router struct {
	next  Handler
	trace []string
}

func (r *Router) Handle(msg string) {
	r.trace = append(r.trace, msg)
	if r.next != nil {
		r.next.Handle(msg)
	}
}

type echo struct{ r *Router }

func (e echo) Handle(msg string) {
	if len(msg) < 3 {
		e.r.next.Handle(msg + "!")
	}
	fmt.Println("echo", msg)
}

// The same program with a goroutine, so every value is behind a lock.
func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done

	r := &Router{}
	r.next = echo{r}
	r.Handle("a")
	fmt.Println(r.trace)
}
