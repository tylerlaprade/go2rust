// *p of a pointer to a slice is Go's copy of the slice: printed with
// Println and Printf, boxed into an interface, and read through a field.
package main

import "fmt"

func add(names *[]string, n string) { *names = append(*names, n) }

func show(names *[]string) { fmt.Println(*names, len(*names)) }

func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done
	var xs []string
	add(&xs, "a")
	add(&xs, "b")
	show(&xs)
	p := &xs
	fmt.Println(*p, (*p)[1])
	f := func(names *[]string) { fmt.Println("closure", *names) }
	f(&xs)
	nums := []int{3, 1}
	np := &nums
	fmt.Printf("%v %d %q %s\n", *np, *np, *p, fmt.Sprint(*np))
	type holder struct{ list *[]int }
	h := holder{np}
	fmt.Println(*h.list, len(*h.list))
	var x any = *np
	nums = append(nums, 9)
	fmt.Printf("%v %v %v\n", x, *np, nums)
}
