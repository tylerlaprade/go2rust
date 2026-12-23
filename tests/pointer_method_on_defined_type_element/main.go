package main

import "fmt"

type code uint32

func (c *code) set(value uint16, length uint8) {
	*c = code(length) | code(value)<<8
}

func (c *code) add(n uint32) {
	*c += code(n)
}

type names []string

func (s *names) push(name string) {
	*s = append(*s, name)
}

type label string

func (l *label) put(text string) {
	*l = label(text)
}

type toggle bool

func (t *toggle) flip() {
	*t = !*t
}

type table struct {
	codes []code
	fixed [3]code
}

func (t *table) fill(literals []uint16) {
	for i, literal := range literals {
		t.codes[literal].set(uint16(i), 1)
	}
}

func main() {
	codes := make([]code, 3)
	codes[1].set(2, 3)
	codes[1].add(1)
	fmt.Println(uint32(codes[0]), uint32(codes[1]), uint32(codes[2]))

	var fixed [2]code
	fixed[1].add(7)
	fmt.Println(uint32(fixed[0]), uint32(fixed[1]))

	t := &table{codes: codes}
	t.fill([]uint16{0, 2})
	t.fixed[2].set(1, 1)
	fmt.Println(uint32(codes[0]), uint32(codes[1]), uint32(codes[2]), uint32(t.fixed[2]))

	lists := make([]names, 2)
	lists[1].push("a")
	lists[1].push("b")
	fmt.Println(len(lists[0]), len(lists[1]), lists[1][1])

	labels := []label{"x", "y"}
	labels[1].put("z")
	fmt.Println(string(labels[0]), string(labels[1]))

	toggles := make([]toggle, 2)
	toggles[0].flip()
	fmt.Println(bool(toggles[0]), bool(toggles[1]))
}
