// Generic functions of another package that take channels, and a generic
// struct of another package with a slice-constrained type parameter,
// instantiated from main (#406, #360).
package main

import (
	"fmt"

	"example.com/genericdepchans/dep"
)

type Table []map[string]int

func main() {
	ch := make(chan int, 3)
	dep.Send(ch, 4)
	dep.Send(ch, 5)
	close(ch)
	fmt.Println(dep.Drain(ch))
	ms := make(chan map[string]int, 1)
	dep.Send(ms, map[string]int{"z": 9})
	close(ms)
	fmt.Println(dep.Drain(ms))
	s := []map[string]int{{"a": 1}, {"a": 2, "b": 2}}
	fmt.Println(dep.Rows[[]map[string]int]{S: s}.Last())
	t := dep.Rows[Table]{S: Table{{"a": 10}, {"a": 5}}}
	fmt.Println(t.Total("a"), t.Last())
}
