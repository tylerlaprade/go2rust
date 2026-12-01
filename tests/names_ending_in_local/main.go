// A binding whose name ends in _local takes another _local, so it stays
// apart from one renamed name_local, and every place that writes it uses
// that name: a string ranged over, a variadic slice, a comma-ok, a select
// receive, a type assertion, a map lookup, a %T operand and a constant.
package main

import "fmt"

func countRunes(s_local string) int {
	n := 0
	for _, r := range s_local {
		if r != ' ' {
			n++
		}
	}
	for i, r := range s_local {
		if i == 0 {
			fmt.Println("first", string(r))
		}
	}
	return n
}

func sum(xs_local ...int) int {
	t := 0
	for _, x := range xs_local {
		t += x
	}
	return t
}

func main() {
	fmt.Println(countRunes("a b c"))
	m := map[string]int{"a": 1}
	v_local, ok_local := m["a"]
	fmt.Println(v_local, ok_local)
	ch := make(chan int, 1)
	ch <- 4
	select {
	case got_local := <-ch:
		fmt.Println(got_local)
	}
	ch <- 5
	select {
	case got_local, ok := <-ch:
		fmt.Println(got_local, ok)
	}
	nums_local := []int{1, 2, 3}
	fmt.Println(sum(nums_local...))
	var x_local any = 3
	if n_local, ok := x_local.(int); ok {
		fmt.Println(n_local)
	}
	ints_local := map[int]int{1: 2}
	for k_local := range ints_local {
		fmt.Println(ints_local[k_local])
	}
	anys_local := map[string]any{"a": 1}
	for k_local := range anys_local {
		fmt.Println(anys_local[k_local])
	}
	f_local := 1.5
	fmt.Printf("%T %T\n", f_local, x_local)
	const s_local = "hello"
	const two_local = 2
	fmt.Println(s_local, two_local*3)
}
