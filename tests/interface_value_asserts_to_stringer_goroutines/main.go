package main

import "fmt"

// A value of one of the program's interfaces asserts to fmt.Stringer, in
// comma-ok form, as a value that panics, and as a type switch case: a value
// type's String and a pointer type's String both count.
type Shape interface{ Area() float64 }
type Namer interface{ Name() string }
type Rect struct{ W, H float64 }
type Circle struct{ R float64 }
type Square struct{ S float64 }

func (r Rect) Area() float64   { return r.W * r.H }
func (c Circle) Area() float64 { return 3 * c.R * c.R }
func (r Rect) Name() string    { return "rect" }
func (r Rect) String() string  { return fmt.Sprintf("Rect(%gx%g)", r.W, r.H) }

func (s *Square) Area() float64  { return s.S * s.S }
func (s *Square) String() string { return fmt.Sprintf("Square(%g)", s.S) }

func describe(s Shape) string {
	switch v := s.(type) {
	case fmt.Stringer:
		return "stringer " + v.String()
	default:
		return fmt.Sprintf("plain %T", v)
	}
}

func mustString(s Shape) (out string) {
	defer func() {
		if r := recover(); r != nil {
			out = fmt.Sprint("panic: ", r)
		}
	}()
	return s.(fmt.Stringer).String()
}

// The same program with a goroutine, so every value is behind a lock.
func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done

	sq := &Square{2}
	shapes := []Shape{Rect{2, 3}, Circle{1}, &Rect{4, 5}, sq}
	for _, s := range shapes {
		if n, ok := s.(Namer); ok {
			fmt.Println("namer:", n.Name())
		}
		if st, ok := s.(fmt.Stringer); ok {
			fmt.Println("stringer:", st.String(), st)
		} else {
			fmt.Println("not a stringer:", s.Area())
		}
		fmt.Println(describe(s))
		fmt.Println(mustString(s))
	}
	sq.S = 7
	st := shapes[3].(fmt.Stringer)
	fmt.Println(st)
	sq.S = 8
	fmt.Println(st.String())
}
