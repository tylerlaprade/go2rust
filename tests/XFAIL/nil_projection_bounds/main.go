package main

import "fmt"

type container struct {
	arr  [4]int
	list []int
	grid [2][3]int
}

func report(action func()) {
	defer func() { fmt.Println(recover()) }()
	action()
}

func checkBounds(i int) {
	var none *container
	report(func() { fmt.Println(none.arr[i]) })
	report(func() { none.arr[i] = 1 })
	report(func() { fmt.Println(&none.arr[i]) })
	report(func() { fmt.Println(none.list[i]) })
	report(func() { fmt.Println(none.grid[i][i]) })
	report(func() { fmt.Println(none.grid[0][i]) })
	report(func() { fmt.Println(none.arr[0]) })
}

func main() {
	checkBounds(9)
}
