package main

import "fmt"

type shelf struct {
	label string
	books int
	below map[int]*shelf
}

func newShelf(label string) *shelf {
	return &shelf{label: label, below: make(map[int]*shelf)}
}

func (s *shelf) put(label string, sizes []int) {
	at := s
	for _, size := range sizes {
		next, ok := at.below[size]
		if !ok {
			next = newShelf(label)
			at.below[size] = next
		}
		at = next
	}
	at.books++
}

func (s *shelf) count(sizes []int) int {
	at := s
	for _, size := range sizes {
		next, ok := at.below[size]
		if !ok {
			return -1
		}
		at = next
	}
	return at.books
}

func main() {
	top := newShelf("top")
	top.put("atlas", []int{9, 4})
	top.put("novel", []int{5})
	top.put("maps", []int{9, 4})
	fmt.Println(top.count([]int{9, 4}), top.count([]int{5}), top.count([]int{9}), top.count([]int{1}), top.count(nil))
	deep := make([]int, 100000)
	top.put("deep", deep)
	fmt.Println(top.count(deep), len(top.below), top.below[9].below[4].label)
}
