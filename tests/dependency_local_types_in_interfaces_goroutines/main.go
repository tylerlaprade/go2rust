package main

import (
	"fmt"

	"example.com/deplocalanygo/dep"
)

type Celsius float64

type ID int

type E string

func (e E) Error() string { return "E:" + string(e) }

func main() {
	type local int8
	done := make(chan bool)
	go func() { done <- true }()
	<-done

	// Types of dep, which main cannot name.
	w := dep.Weight()
	fmt.Println(w)
	fmt.Printf("%v %T %d\n", w, w, w)
	for _, v := range dep.Mixed() {
		fmt.Printf("%v %T\n", v, v)
	}
	fmt.Println(dep.Mixed()...)
	var x any = dep.Weight()
	fmt.Println(x == dep.Weight(), x == w, x == any(3))
	fmt.Printf("%v %T\n", dep.Convert(), dep.Convert())
	m := dep.Values()
	fmt.Printf("%v %T %v %T\n", m["names"], m["names"], m["level"], m["level"])
	fmt.Println(m["level"] == m["level"], m["level"] == dep.Weight())
	h := dep.Hold()
	fmt.Println(h.V, h)
	copied := h.V
	fmt.Println(copied == h.V)

	// Types of main, which dep cannot name.
	fmt.Println(dep.Show(Celsius(1.5)), dep.Show(local(-3)), dep.Show(ID(4)))
	fmt.Println(dep.Same(ID(4), ID(4)), dep.Same(ID(4), ID(5)), dep.Same(local(1), local(1)), dep.Same(ID(1), 1))
	fmt.Println(dep.Keep(local(7))...)

	// Defined scalar errors, either way.
	fmt.Println(dep.Show(E("x")), dep.AsError(E("x")), dep.AsError(ID(1)))
	failure := dep.Fail()
	err, ok := failure.(error)
	fmt.Printf("%v %T %v %v\n", failure, failure, ok, err)
}
