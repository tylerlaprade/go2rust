// A []error prints each error by its message and a nil one as <nil>, as a
// variable, a field, a receiver's field, a struct's field and an array of
// errors (#468). Here a goroutine runs first.
package main

import (
	"errors"
	"fmt"
)

type Report struct {
	Name string
	Errs []error
	Two  [2]error
}

func (r *Report) Show() {
	fmt.Println(r.Errs, len(r.Errs))
	fmt.Printf("%v|%v\n", r.Errs, r.Two)
}

type valErr struct{ code int }

func (v valErr) Error() string { return fmt.Sprint("code ", v.code) }

func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done
	errs := []error{errors.New("a"), nil, valErr{3}, fmt.Errorf("wrap: %w", errors.New("b"))}
	fmt.Println(errs, len(errs))
	fmt.Printf("%v %s\n", errs, errs[:1])
	s := fmt.Sprint(errs)
	fmt.Println(s)
	r := Report{Name: "x", Errs: errs[:2]}
	r.Two[1] = errors.New("two")
	r.Show()
	fmt.Println(r)
	fmt.Printf("%+v\n", r)
	var none []error
	fmt.Println(none, Report{})
	for _, e := range errs {
		fmt.Print(e, ";")
	}
	fmt.Println()
}
