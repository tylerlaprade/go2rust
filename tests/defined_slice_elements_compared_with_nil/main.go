// An element of a defined slice type compared with nil, g[i] == nil, is
// nil when the element's slice is.
package main

import "fmt"

type Row []int

type Grid []Row

func main() {
	g := Grid{Row{1}, nil, Row{}}
	for i := range g {
		fmt.Println(i, g[i] == nil, g[i] != nil, len(g[i]))
	}
	var arr [2]Row
	arr[1] = Row{5}
	fmt.Println(arr[0] == nil, arr[1] == nil)
	g = append(g, nil)
	fmt.Println(g[3] == nil, len(g))
}
