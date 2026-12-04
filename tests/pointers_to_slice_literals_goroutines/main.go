package main

import "fmt"

func push(s *[]string, v string) { *s = append(*s, v) }

func count(a []string) int { return len(a) }

type Queue struct {
	items *[]string
}

func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done
	a := &[]int{12, 13}
	(*a)[1] = 30
	*a = append(*a, 40)
	fmt.Println(*a, (*a)[0], len(*a))

	names := &[]string{"ann"}
	push(names, "bob")
	q := Queue{items: names}
	push(q.items, "cy")
	fmt.Println(*names, count(*q.items), (*q.items)[2])

	empty := &[]string{}
	fmt.Println(len(*empty), *empty == nil)
	for i, n := range *names {
		fmt.Print(i, ":", n, " ")
	}
	fmt.Println()
}
