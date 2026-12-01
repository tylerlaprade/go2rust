package main

import "fmt"

// Struct types declared in functions, compared through interfaces.

func box(a, b int) any {
	type pair struct{ A, B int }
	return pair{a, b}
}

func nested() any {
	type inner struct{ P struct{ X int } }
	return inner{}
}

type Shape interface{ Area() int }

type square struct{ side int }

func (s square) Area() int { return s.side * s.side }

func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done

	x, y, z := box(1, 2), box(1, 2), box(2, 1)
	fmt.Println(x == y, x == z, x != z)
	fmt.Println(nested() == nested())
	switch x {
	case z:
		fmt.Println("z")
	case y:
		fmt.Println("y")
	}
	type local struct {
		S string
		N [2]int
	}
	var l any = local{"s", [2]int{1, 2}}
	fmt.Println(l == any(local{"s", [2]int{1, 2}}), l == any(local{"t", [2]int{1, 2}}), l == x)
	values := []any{x, l, nested()}
	for i, v := range values {
		for j, w := range values {
			if v == w {
				fmt.Print(i, j, " ")
			}
		}
	}
	fmt.Println()
	var s, t Shape = square{2}, square{2}
	fmt.Println(s == t)
}
