package main

import (
	"fmt"
	"math"
	"strconv"
	"strings"
)

const greeting = "hello"

type person struct {
	name string
	age  int
	tags [2]string
}

func (p person) hello(to string) string { return greeting + ", " + to + " from " + p.name }

func swap(a, b string) (string, string) { return b, a }

func total(xs [2]int, by int) (n int) {
	for _, x := range xs {
		n += x
	}
	return n + by
}

func main() {
	p := person{name: "Ann", age: 3}
	q := p
	q.name += "e"
	q.tags[1] = p.name
	fmt.Println(p.hello("Bob"), q == p, len(q.name), q.tags[1] < "b")
	a, b := swap(p.name, q.name)
	a, b = b, a
	fmt.Printf("%s|%-5s|%5d|%v%%\n", a, b, p.age, true)
	by := map[string]int{"a": 1}
	fmt.Println(total([2]int{1, 2}, by["a"]))
	v, ok := by["zz"]
	fmt.Println(v, ok, strconv.Itoa(p.age)+"!", strings.TrimSpace(" x "), math.Sqrt(16) > 3)
	people := []person{p, q}
	for i, x := range people {
		x.age++
		fmt.Println(i, x.name, x.age/p.age, x.age%2, 1<<3, x.age<<2)
	}
	var arr [3]int
	arr[p.age-1] = 4
	s := fmt.Sprintf("%03d", arr[2])
	switch s {
	case "004":
		fmt.Println("four")
	default:
		fmt.Println("no")
	}
	for i, c := range s {
		fmt.Println(i, c)
	}
}
