// err = r.(error) assigns the error the assertion finds, in a function and
// in the deferred recover of a named result, for an error value and for a
// runtime error.
package main

import (
	"errors"
	"fmt"
)

func catch(f func()) (err error) {
	defer func() {
		if r := recover(); r != nil {
			err = r.(error)
		}
	}()
	f()
	return nil
}

func main() {
	var err error
	var r any = errors.New("x")
	err = r.(error)
	e2 := r.(error)
	var e3 error = r.(error)
	fmt.Println(err, e2, e3)
	fmt.Println(catch(func() { panic(errors.New("boom")) }))
	xs := []int{}
	i := 1
	fmt.Println(catch(func() { _ = xs[i] }))
}
