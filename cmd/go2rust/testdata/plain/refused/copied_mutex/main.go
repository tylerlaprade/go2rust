package main

import (
	"fmt"
	"sync"
)

type state struct {
	mu   sync.Mutex
	name string
}

func (s *state) set(name string) {
	s.mu.Lock()
	defer s.mu.Unlock()
	s.name = name
}

func (s *state) get() string {
	s.mu.Lock()
	defer s.mu.Unlock()
	return s.name
}

func show(s *state, name string) {
	s.set("new")
	fmt.Println(name)
}

func main() {
	s := &state{name: "old"}
	show(s, s.get())
}
