package main

import "fmt"

// append with nothing to append returns its slice: a header that shares the
// slice's array. The same program with a goroutine, so every value is
// behind a lock.

type Values []int

type holder struct{ items []int }

func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done

	s := []int{1, 2}
	t := append(s)
	t[0] = 9
	fmt.Println(s, t, len(append(s)))
	t = append(t, 3)
	fmt.Println(s, t)

	var a any = append([]bool{})
	fmt.Println(a, append([]int{4}))

	v := append(Values{5, 6})
	fmt.Println(v, len(v))

	h := holder{items: []int{7}}
	w := append(h.items)
	w[0] = 70
	fmt.Println(h.items, w)

	var none []int
	fmt.Println(append(none) == nil)
}
