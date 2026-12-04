// return f() where f's results go into result slots of other types: a
// concrete struct into a program interface, an int and a slice into any,
// a pointer error type into error, in a method, a closure and a function
// with a deferred result update.
package main

import (
	"errors"
	"fmt"
)

type Shape interface{ Area() float64 }

type Rect struct{ W, H float64 }

func (r Rect) Area() float64 { return r.W * r.H }

type MyErr struct{ code int }

func (e *MyErr) Error() string { return fmt.Sprint("code ", e.code) }

func rect(w, h float64) (Rect, error) {
	if w < 0 {
		return Rect{}, errors.New("negative")
	}
	return Rect{w, h}, nil
}

func shape(w, h float64) (Shape, error) { return rect(w, h) }

func anyPair() (any, any) { return pair() }

func pair() (int, []string) { return 7, []string{"x"} }

func check(c int) (int, *MyErr) {
	if c != 0 {
		return c, &MyErr{c}
	}
	return 0, nil
}

func checked(c int) (n int, err error) {
	defer func() { n++ }()
	return check(c)
}

func main() {
	s, err := shape(2, 3)
	fmt.Println(s.Area(), err)
	_, err = shape(-1, 3)
	fmt.Println(err)
	a, b := anyPair()
	fmt.Printf("%v %T %v %T\n", a, a, b, b)
	n, err := checked(4)
	fmt.Println(n, err)
	f := func() (any, error) { return rect(1, 1) }
	v, e := f()
	fmt.Println(v, e)
	shapes := make(chan Shape)
	go func() {
		s, _ := shape(4, 5)
		shapes <- s
	}()
	fmt.Println((<-shapes).Area())
}
