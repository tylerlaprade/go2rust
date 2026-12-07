// A defined slice of an anonymous struct type, type Path []struct{ X, Y int },
// prints with Println, %v and %+v as its elements' fields.
package main

import "fmt"

type Path []struct{ X, Y int }

func (p *Path) Add(x, y int) { *p = append(*p, struct{ X, Y int }{x, y}) }

type Table []struct {
	Name string
	Tags []string
}

func main() {
	var p Path
	p.Add(1, 2)
	p.Add(3, 4)
	fmt.Println(p, len(p))
	fmt.Printf("%v %+v\n", p, p)
	t := Table{{"a", []string{"x"}}, {"b", nil}}
	fmt.Println(t)
	fmt.Printf("%+v\n", t)
	var empty Path
	fmt.Println(empty, len(empty))
}
