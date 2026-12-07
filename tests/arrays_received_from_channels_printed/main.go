// An array received from a channel, <-ch, is the array itself: it prints
// with Println, %v and %+v, as an array of structs, of arrays and of
// numbers, and assigned to a variable it is a copy of its own.
package main

import "fmt"

type Cell struct{ Mark string }

func main() {
	grids := make(chan [2][2]Cell, 3)
	var g [2][2]Cell
	g[0][1].Mark = "O"
	for i := 0; i < 3; i++ {
		grids <- g
	}
	fmt.Println(<-grids)
	fmt.Printf("%v\n", <-grids)
	fmt.Printf("%+v\n", <-grids)

	nums := make(chan [3]int, 2)
	nums <- [3]int{1, 2, 3}
	nums <- [3]int{4, 5, 6}
	fmt.Println(<-nums, len(nums))
	got := <-nums
	got[0] = 40
	fmt.Println(got)

	cells := make(chan [2]Cell, 1)
	cells <- [2]Cell{{"a"}, {"b"}}
	fmt.Printf("%+v\n", <-cells)
}
