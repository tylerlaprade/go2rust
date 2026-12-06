// Storing into a slice or array of a defined slice type: arr[i] = Row{5},
// append(g, Row{1}, nil, r) and append(g, other...) put each row's
// newtype in the element, as a literal's elements are.
package main

import "fmt"

type Row []int

type Grid []Row

func main() {
	var arr [3]Row
	arr[1] = Row{5}
	arr[2] = Row{}
	fmt.Println(arr, len(arr[0]), len(arr[2]))
	r := Row{7, 8}
	g := Grid{}
	g = append(g, Row{1}, nil, r)
	r[0] = 70
	g = append(g, Grid{{2}, {3}}...)
	fmt.Println(g, len(g), len(g[1]))
	s := make([]Row, 2)
	s[0] = Row{4}
	s = append(s, Row{6, 6})
	fmt.Println(s, len(s[1]))
}
