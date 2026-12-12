// A range that assigns to variables it already has assigns the key and
// the value as one assignment: `for i, x[i] = range y` indexes x with i
// as it was before the iteration, as `i, x[i] = k, v` would (Go's
// test/range.go).
package main

import "fmt"

func main() {
	x := []int{10, 20}
	y := []int{99}
	i := 1
	for i, x[i] = range y {
		break
	}
	fmt.Println(i, x)

	r := []rune{'a', 'b'}
	j := 1
	for j, r[j] = range "c" {
		break
	}
	fmt.Println(j, string(r))

	m := map[string]int{}
	k := "first"
	for k, m[k] = range map[string]int{"second": 2} {
	}
	fmt.Println(k, m)

	a := [3]int{}
	n := 2
	for n, a[n] = range [2]int{7, 8} {
	}
	fmt.Println(n, a)
}
