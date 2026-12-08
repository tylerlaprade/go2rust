// interface{}(x) is any(x): the value is boxed, whether x is a literal, a
// named constant or a variable, and wherever the conversion is written. A
// string constant is boxed as a string.
package main

import (
	"fmt"
	"sync"
)

const greeting = "hello"
const answer = 42

type Empty = interface{}

func main() {
	a := interface{}("x")
	b := interface{}(2.5)
	c := any(true)
	d := interface{}(greeting)
	e := any(answer)
	f := Empty(false)
	fmt.Println(a, b, c, d, e, f)
	fmt.Println(a == "x", c == true, d == "hello", e == 42, f == true)
	var g any = greeting
	fmt.Printf("%T %T %T %T %T %T\n", a, b, c, d, e, g)
	fmt.Println(g == "hello", g == d)

	switch i := interface{}("hello"); i {
	case 42:
		fmt.Println("42")
	case "hello":
		fmt.Println("matched hello")
	}
	switch i := interface{}(1.0); i {
	case 1:
		fmt.Println("int 1")
	case 1.0:
		fmt.Println("float 1")
	}
	if k := interface{}(3); k == 3 {
		fmt.Println("three", k)
	}
	vals := []interface{}{interface{}(1), any("two"), interface{}(true)}
	fmt.Println(vals...)

	var mu sync.Mutex
	var wg sync.WaitGroup
	boxed := make([]any, 0, 2)
	for _, s := range []string{"p", "q"} {
		wg.Add(1)
		go func() {
			defer wg.Done()
			mu.Lock()
			defer mu.Unlock()
			boxed = append(boxed, interface{}(s))
		}()
	}
	wg.Wait()
	fmt.Println(len(boxed), boxed[0] == "p" || boxed[0] == "q")
}
