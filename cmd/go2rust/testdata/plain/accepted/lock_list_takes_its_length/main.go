package main

import (
	"fmt"
	"sync"
)

type task struct {
	id    int
	title string
}

type board struct {
	mu    sync.Mutex
	tasks []task
}

func (b *board) add(title string) {
	b.mu.Lock()
	defer b.mu.Unlock()
	b.tasks = append(b.tasks, task{id: len(b.tasks) + 1, title: title})
}

func (b *board) again() {
	b.mu.Lock()
	defer b.mu.Unlock()
	b.tasks = append(b.tasks, b.tasks[0])
}

func (b *board) last() (int, string) {
	b.mu.Lock()
	defer b.mu.Unlock()
	return b.tasks[len(b.tasks)-1].id, b.tasks[len(b.tasks)-1].title
}

type state struct {
	n     int
	items []int
}

func (s *state) add(n int) { s.n += n }

type store struct {
	mu sync.Mutex
	st state
}

func (s *store) grow() (int, int) {
	s.mu.Lock()
	defer s.mu.Unlock()
	s.st.items = append(s.st.items, s.st.n)
	s.st.add(s.st.n)
	return s.st.n, len(s.st.items)
}

func main() {
	b := &board{}
	b.add("write")
	b.add("test")
	id, title := b.last()
	fmt.Println(id, title)
	b.again()
	id, title = b.last()
	fmt.Println(id, title)
	s := &store{st: state{n: 3}}
	for range 2 {
		n, size := s.grow()
		fmt.Println(n, size)
	}
}
