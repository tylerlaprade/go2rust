package main

import "fmt"

type step struct {
	number int
	before *step
}

func find(steps []*step, number int) *step {
	for _, s := range steps {
		if s.number == number {
			return s
		}
	}
	return nil
}

func depth(s *step) int {
	n := 0
	for s != nil {
		n++
		s = s.before
	}
	return n
}

func first(s *step) int {
	if s == nil {
		return -1
	}
	for s.before != nil {
		s = s.before
	}
	return s.number
}

func even(s *step) bool {
	return s != nil && s.number%2 == 0
}

func show(s *step) {
	if s == nil {
		fmt.Println("nothing")
		return
	}
	fmt.Println("step", s.number)
}

type tag struct{ name string }

func older(s *step) (found *step) {
	found = s
	if found == nil {
		return
	}
	found = found.before
	return
}

func copies(steps []*step) {
	if s := find(steps, 5); s != nil {
		c := *s
		c.number = 50
		fmt.Println(c.number, s.number, c.before == s.before)
	}
	s := find(steps, 6)
	c := *s
	c.before = nil
	fmt.Println(c.before == nil, s.before == nil)
	tags := []*tag{{"a"}, {"b"}}
	for _, t := range tags {
		c := *t
		c.name += "!"
		t.name += "?"
		fmt.Println(c.name, t.name)
	}
}

func main() {
	var steps []*step
	var last *step
	for i := range 1000 {
		last = &step{i, last}
		steps = append(steps, last)
	}
	fmt.Println(depth(last), depth(nil), depth(find(steps, 41)))
	if found := find(steps, 1000); found == nil {
		fmt.Println("no such step")
	}
	if found := find(steps, 8); found != nil && even(found) {
		fmt.Println(found.number, even(found.before), even(nil))
	}
	fmt.Println(first(last), first(nil))
	show(last)
	show(nil)
	show(&step{number: 3})
	show(find(steps, 2000))
	show(older(find(steps, 4)))
	show(older(nil))
	copies(steps)
	fmt.Println(find(steps, 7).before.number, find(steps, 0).before == nil, find(steps, 9) == steps[9])
}
