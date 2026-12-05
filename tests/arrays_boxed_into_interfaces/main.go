package main

import "fmt"

// An array literal boxed into an interface is the array's value, of its
// own element type: x.([2]int) finds it, a []any holds it, and a map[any]
// keys it as the array it is.

type Grid [2][2]int

func main() {
	var x any = [2]int{1, 2}
	a, ok := x.([2]int)
	fmt.Println(a, ok, x == [2]int{1, 2})
	xs := []any{[3]float64{1, 2.5}, [2]uint8{7}, Grid{{1}, {2, 3}}, [2]string{"a"}, [2]int{}}
	for _, v := range xs {
		switch t := v.(type) {
		case [3]float64:
			fmt.Println("f", t[1])
		case [2]uint8:
			fmt.Println("u", t[0])
		case Grid:
			fmt.Println("g", t[1][1])
		case [2]string:
			fmt.Println("s", t[0])
		case [2]int:
			fmt.Println("i", t)
		}
	}
	fmt.Printf("%v %T\n", xs[0], xs[1])

	m := map[any]string{1: "int", "1": "string", 1.0: "float", [2]int{}: "zeros"}
	m[[2]int{1, 2}] = "pair"
	fmt.Println(m[[2]int{}], m[[2]int{1, 2}], m[x], len(m))
	var k any = [2]int{}
	delete(m, k)
	fmt.Println(len(m), m[[2]int{}] == "")
}
