package main

import "fmt"

type encoder interface {
	encode(text string) int
	reset()
}

type history struct {
	seen int
}

func (h *history) reset() {
	h.seen = 0
}

type fast struct {
	history
	name string
}

func (f *fast) encode(text string) int {
	f.seen += len(text)
	return f.seen
}

type slow struct {
	history
}

func (s *slow) encode(text string) int {
	s.seen += 2 * len(text)
	return s.seen
}

func main() {
	f := &fast{name: "fast"}
	for _, e := range []encoder{f, &slow{}} {
		fmt.Println(e.encode("abc"), e.encode("de"))
		e.reset()
		fmt.Println(e.encode("f"))
	}
	fmt.Println(f.name, f.seen)
}
