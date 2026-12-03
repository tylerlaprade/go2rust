package main

import "fmt"

// A *T stored in an interface asserts to another interface T's value
// methods implement: *T's method set has them too.
type Shape interface{ Area() float64 }
type Namer interface{ Name() string }
type Rect struct{ W, H float64 }

func (r Rect) Area() float64 { return r.W * r.H }
func (r Rect) Name() string  { return fmt.Sprint("rect ", r.W) }

// The same program with a goroutine, so every value is behind a lock.
func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done

	r := &Rect{4, 5}
	var s Shape = r
	if n, ok := s.(Namer); ok {
		fmt.Println("namer:", n.Name())
	}
	var a any = r
	if n, ok := a.(Namer); ok {
		fmt.Println("any namer:", n.Name())
	}
	r.W = 9
	fmt.Println(s.(Namer).Name(), a.(Namer).Name())
	switch v := s.(type) {
	case Namer:
		fmt.Println("switch namer", v.Name())
	}
}
