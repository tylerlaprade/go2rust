// A pointer to an interface{} variable reads the value the variable holds,
// a copy of it, which a later write through the pointer or to the variable
// does not change, and writes it (#454).
package main

import "fmt"

type Box struct{ V any }

func read(p *any) any { return *p }

func main() {
	var y any = 1
	q := &y
	fmt.Println(*q)
	z := *q
	*q = "t"
	fmt.Println(z, y, *q)
	var w any
	w = *q
	y = 2.5
	fmt.Println(w, read(q), read(&w))
	b := &Box{V: []int{1}}
	pv := &b.V
	fmt.Println(*pv)
	if s, ok := (*q).(float64); ok {
		fmt.Println("float", s)
	}
	switch v := (*q).(type) {
	case float64:
		fmt.Println("switch", v)
	}
	fmt.Println(*q == any(2.5))
}
