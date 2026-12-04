package main

import "fmt"

func next() int { return 1 }

type shelf struct {
	slots map[int]string
	base  int
}

func (s *shelf) take(offset int) string {
	name, ok := s.slots[s.base+offset]
	if !ok {
		return "empty"
	}
	delete(s.slots, s.base+offset)
	return name
}

func main() {
	m := map[int]string{1: "one", 2: "two", 3: "three", 4: "four"}
	k := 1
	f := func() int { return 2 }
	delete(m, k+f())
	fmt.Println(len(m), m[k+next()], m[k*2+next()])
	v, ok := m[k+f()]
	fmt.Println(v == "", ok)
	m[k+next()+1] = "FOUR"
	delete(m, k+next())
	fmt.Println(m)

	shifts := map[uint8]bool{}
	for i := uint8(0); i < 4; i++ {
		shifts[1<<i] = true
	}
	delete(shifts, 1<<2)
	fmt.Println(shifts, shifts[1<<1], shifts[1<<2])

	s := map[string]int{"ab": 1, "abc": 2}
	p := "a"
	delete(s, p+"b")
	fmt.Println(s, s[p+"bc"])

	sh := &shelf{slots: map[int]string{10: "atlas", 11: "almanac"}, base: 10}
	fmt.Println(sh.take(1), sh.take(1), sh.take(0), len(sh.slots))
}
