package main

import (
	"fmt"
	"sync"
)

type notes struct {
	mu    sync.Mutex
	words []string
}

func (n *notes) line() string {
	n.mu.Lock()
	defer n.mu.Unlock()
	s := ""
	for i, w := range n.words {
		if i > 0 {
			s += ", "
		}
		s += w
	}
	return s
}

type tally struct {
	mu    sync.Mutex
	total int
}

func (t *tally) share(people int) int {
	t.mu.Lock()
	defer t.mu.Unlock()
	t.total /= people
	return t.total
}

func (t *tally) rest(people int) int {
	t.mu.Lock()
	defer t.mu.Unlock()
	t.total %= people
	return t.total
}

func (t *tally) half(people int) (int, int, int) {
	t.mu.Lock()
	defer t.mu.Unlock()
	return t.total / people, t.total % people, -t.total
}

func main() {
	n := &notes{words: []string{"a", "b"}}
	fmt.Println(n.line())
	t := &tally{total: 47}
	fmt.Println(t.share(4))
	half, rest, negative := t.half(2)
	fmt.Println(half, rest, negative)
	fmt.Println(t.rest(4))
}
