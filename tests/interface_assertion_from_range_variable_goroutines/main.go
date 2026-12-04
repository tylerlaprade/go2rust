// An interface-to-interface assertion on a range variable, x.(Named) for x
// ranging over a []Describer, gives a variable of its own whose methods are
// called as any interface variable's are.
package main

import "fmt"

type Named interface{ Name() string }

type Describer interface {
	Named
	Describe() string
}

type Base struct{ ID int }

func (b Base) Name() string     { return fmt.Sprintf("base-%d", b.ID) }
func (b Base) Describe() string { return "I am " + b.Name() }

func main() {
	names := make(chan string, 1)
	go func() { names <- Base{9}.Name() }()
	fmt.Println(<-names)
	ds := []Describer{Base{1}, Base{2}}
	for _, x := range ds {
		if nm, ok := x.(Named); ok {
			fmt.Println("named:", nm.Name())
		}
		y := x
		if nm2, ok := y.(Named); ok {
			fmt.Println("via copy:", nm2.Name())
		}
		n2 := x.(Named)
		fmt.Println(n2.Name())
	}
	for i := range ds {
		if n, ok := ds[i].(Named); ok {
			fmt.Println("indexed:", n.Name())
		}
	}
}
