// A range's value variable is the element as it was when the iteration
// began: a body that removes the element with append, or writes the next
// one, does not change it. An array is ranged over as a copy. The goroutine
// makes the program use thread-safe cells.
package main

import "fmt"

type room struct{ items []string }

type pair struct {
	k string
	v int
}

func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done
	r := &room{items: []string{"lamp", "coin", "key"}}
	for i, it := range r.items {
		if it == "lamp" {
			r.items = append(r.items[:i], r.items[i+1:]...)
			fmt.Println("took", it, "left", r.items)
			break
		}
	}
	nums := []int{1, 2, 3}
	for i, n := range nums {
		if i == 0 {
			nums[1] = 20
			nums[0] = 10
		}
		fmt.Println(i, n)
	}
	words := []string{"a", "b", "c"}
	for i, w := range words {
		words[i] = w + "!"
		if i+1 < len(words) {
			words[i+1] = "x"
		}
		fmt.Println(w, words[i])
	}
	pairs := []pair{{"a", 1}, {"b", 2}}
	for i, p := range pairs {
		pairs[i].v *= 10
		if i == 0 {
			pairs[1] = pair{"c", 3}
		}
		fmt.Println(p.k, p.v)
	}
	arr := [3]string{"x", "y", "z"}
	for i, s := range arr {
		if i < 2 {
			arr[i+1] = s + s
		}
		fmt.Print(s, " ")
	}
	fmt.Println(arr)
	queue := []string{"first", "second"}
	for _, job := range queue {
		queue = append(queue[:0], "replaced")
		fmt.Println("job", job)
	}
	fmt.Println(r.items, nums, words, pairs, queue)
}
