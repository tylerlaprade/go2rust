package main

import "fmt"

// The elements of a composite literal are evaluated in source order, even
// when their keys put them in another order.
var results string

func f(x int) int { results += fmt.Sprintf("_%d", x); return x }

type pair struct{ x, y int }

func main() {
	a := [19]int{1: f(1), 0: f(0), 2: f(2), 6, 7}
	b := [2]int{1: f(4), 0: f(3)}
	_ = pair{y: f(6), x: f(5)}
	_ = map[int]int{f(f(9) + 1): f(8), 0: f(7), f(22): -1}
	s := []int{3: f(30), 1: f(10)}
	nested := [][]int{1: {f(41)}, 0: {f(40)}}
	fmt.Println(results)
	fmt.Println(a[0], a[1], a[2], a[3], a[4], b, s, nested)
}
