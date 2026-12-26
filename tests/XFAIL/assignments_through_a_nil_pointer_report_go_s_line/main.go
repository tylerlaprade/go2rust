package main

import "runtime"

type box struct {
	n    int
	b    bool
	arr  [3]int
	s    []int
	m    map[int]int
	next *box
}

func report(name string) {
	message := recover().(runtime.Error).Error()
	pc := make([]uintptr, 16)
	frames := runtime.CallersFrames(pc[:runtime.Callers(1, pc)])
	for {
		frame, more := frames.Next()
		if frame.Function == "main.main.func1" || !more {
			println(name, "not found")
			return
		}
		if len(frame.Function) > 11 && frame.Function[:11] == "main.stores" {
			println(name, frame.Line, message)
			return
		}
	}
}

//go:noinline
func stores0(p *box, r *int, i int) int {
	defer report("a field")
	p.n =
		p.
			n
	return i
}

//go:noinline
func stores1(p *box, r *int, i int) int {
	defer report("a field in a sum")
	p.n =
		1 +
			p.
				n
	return i
}

//go:noinline
func stores2(p *box, r *int, i int) int {
	defer report("another field")
	p.n =
		p.
			arr[1]
	return i
}

//go:noinline
func stores3(p *box, r *int, i int) int {
	defer report("an element at a constant index")
	p.arr[1] =
		1 +
			p.
				n
	return i
}

//go:noinline
func stores4(p *box, r *int, i int) int {
	defer report("an element of a map")
	p.m[i] =
		1 +
			p.
				n
	return i
}

//go:noinline
func stores5(p *box, r *int, i int) int {
	defer report("through a field's pointer")
	p.next.n =
		1 +
			p.
				n
	return i
}

//go:noinline
func stores6(p *box, r *int, i int) int {
	defer report("a pointer")
	*r =
		1 +
			*r
	return i
}

//go:noinline
func stores7(p *box, r *int, i int) int {
	defer report("a variable")
	i =
		1 +
			p.
				n
	return i
}

//go:noinline
func stores8(p *box, r *int, i int) int {
	defer report("a bounds check after the read")
	p.n =
		p.
			s[i]
	return i
}

//go:noinline
func stores9(p *box, r *int, i int) int {
	defer report("a bounds check after an array element's read")
	p.arr[1] =
		p.
			s[i]
	return i
}

//go:noinline
func stores10(p *box, r *int, i int) int {
	defer report("a division after the read")
	p.n =
		p.
			n /
			i
	return i
}

//go:noinline
func stores11(p *box, r *int, i int) int {
	defer report("a condition around the read")
	p.b =
		i > 0 &&
			p.
				b
	return i
}

//go:noinline
func stores12(p *box, r *int, i int) int {
	defer report("another pointer")
	p.n =
		1 +
			*r
	return i
}

//go:noinline
func stores13(p *box, r *int, i int) int {
	defer report("an append in place")
	p.s = append(
		p.
			s,
		1)
	return i
}

//go:noinline
func stores14(p *box, r *int, i int) int {
	defer report("a literal's element read first")
	i =
		p.
			n +
			len([]int{
				*r})
	return i
}

//go:noinline
func stores15(p *box, r *int, i int) int {
	defer report("a struct on the heap")
	p.next =
		&box{
			n: *r}
	return i
}

//go:noinline
func stores16(p *box, r *int, i int) int {
	defer report("a field in an if")
	if i > 0 {
		p.n =
			p.
				n
	}
	return i
}

//go:noinline
func stores17(p *box, r *int, i int) int {
	defer report("a field in a loop")
	for range i {
		p.n =
			p.
				n
	}
	return i
}

//go:noinline
func stores18(p *box, r *int, i int) int {
	defer report("a field in a sum in an if")
	if i > 0 {
		p.n =
			1 +
				p.
					n
	}
	return i
}

//go:noinline
func stores19(p *box, r *int, i int) int {
	defer report("a field in a sum in a loop")
	for range i {
		p.n =
			1 +
				p.
					n
	}
	return i
}

//go:noinline
func stores20(p *box, r *int, i int) int {
	defer report("another field in an if")
	if i > 0 {
		p.n =
			p.
				arr[1]
	}
	return i
}

//go:noinline
func stores21(p *box, r *int, i int) int {
	defer report("another field in a loop")
	for range i {
		p.n =
			p.
				arr[1]
	}
	return i
}

//go:noinline
func stores22(p *box, r *int, i int) int {
	defer report("an element at a constant index in an if")
	if i > 0 {
		p.arr[1] =
			1 +
				p.
					n
	}
	return i
}

//go:noinline
func stores23(p *box, r *int, i int) int {
	defer report("an element at a constant index in a loop")
	for range i {
		p.arr[1] =
			1 +
				p.
					n
	}
	return i
}

//go:noinline
func stores24(p *box, r *int, i int) int {
	defer report("an element of a map in an if")
	if i > 0 {
		p.m[i] =
			1 +
				p.
					n
	}
	return i
}

//go:noinline
func stores25(p *box, r *int, i int) int {
	defer report("an element of a map in a loop")
	for range i {
		p.m[i] =
			1 +
				p.
					n
	}
	return i
}

//go:noinline
func stores26(p *box, r *int, i int) int {
	defer report("through a field's pointer in an if")
	if i > 0 {
		p.next.n =
			1 +
				p.
					n
	}
	return i
}

//go:noinline
func stores27(p *box, r *int, i int) int {
	defer report("through a field's pointer in a loop")
	for range i {
		p.next.n =
			1 +
				p.
					n
	}
	return i
}

//go:noinline
func stores28(p *box, r *int, i int) int {
	defer report("a pointer in an if")
	if i > 0 {
		*r =
			1 +
				*r
	}
	return i
}

//go:noinline
func stores29(p *box, r *int, i int) int {
	defer report("a pointer in a loop")
	for range i {
		*r =
			1 +
				*r
	}
	return i
}

//go:noinline
func stores30(p *box, r *int, i int) int {
	defer report("a variable in an if")
	if i > 0 {
		i =
			1 +
				p.
					n
	}
	return i
}

//go:noinline
func stores31(p *box, r *int, i int) int {
	defer report("a variable in a loop")
	for range i {
		i =
			1 +
				p.
					n
	}
	return i
}

//go:noinline
func stores32(p *box, r *int, i int) int {
	defer report("a bounds check after the read in an if")
	if i > 0 {
		p.n =
			p.
				s[i]
	}
	return i
}

//go:noinline
func stores33(p *box, r *int, i int) int {
	defer report("a bounds check after the read in a loop")
	for range i {
		p.n =
			p.
				s[i]
	}
	return i
}

//go:noinline
func stores34(p *box, r *int, i int) int {
	defer report("a bounds check after an array element's read in an if")
	if i > 0 {
		p.arr[1] =
			p.
				s[i]
	}
	return i
}

//go:noinline
func stores35(p *box, r *int, i int) int {
	defer report("a bounds check after an array element's read in a loop")
	for range i {
		p.arr[1] =
			p.
				s[i]
	}
	return i
}

//go:noinline
func stores36(p *box, r *int, i int) int {
	defer report("a division after the read in an if")
	if i > 0 {
		p.n =
			p.
				n /
				i
	}
	return i
}

//go:noinline
func stores37(p *box, r *int, i int) int {
	defer report("a division after the read in a loop")
	for range i {
		p.n =
			p.
				n /
				i
	}
	return i
}

//go:noinline
func stores38(p *box, r *int, i int) int {
	defer report("a condition around the read in an if")
	if i > 0 {
		p.b =
			i > 0 &&
				p.
					b
	}
	return i
}

//go:noinline
func stores39(p *box, r *int, i int) int {
	defer report("a condition around the read in a loop")
	for range i {
		p.b =
			i > 0 &&
				p.
					b
	}
	return i
}

//go:noinline
func stores40(p *box, r *int, i int) int {
	defer report("another pointer in an if")
	if i > 0 {
		p.n =
			1 +
				*r
	}
	return i
}

//go:noinline
func stores41(p *box, r *int, i int) int {
	defer report("another pointer in a loop")
	for range i {
		p.n =
			1 +
				*r
	}
	return i
}

//go:noinline
func stores42(p *box, r *int, i int) int {
	defer report("an append in place in an if")
	if i > 0 {
		p.s = append(
			p.
				s,
			1)
	}
	return i
}

//go:noinline
func stores43(p *box, r *int, i int) int {
	defer report("an append in place in a loop")
	for range i {
		p.s = append(
			p.
				s,
			1)
	}
	return i
}

//go:noinline
func stores44(p *box, r *int, i int) int {
	defer report("a literal's element read first in an if")
	if i > 0 {
		i =
			p.
				n +
				len([]int{
					*r})
	}
	return i
}

//go:noinline
func stores45(p *box, r *int, i int) int {
	defer report("a literal's element read first in a loop")
	for range i {
		i =
			p.
				n +
				len([]int{
					*r})
	}
	return i
}

//go:noinline
func stores46(p *box, r *int, i int) int {
	defer report("a struct on the heap in an if")
	if i > 0 {
		p.next =
			&box{
				n: *r}
	}
	return i
}

//go:noinline
func stores47(p *box, r *int, i int) int {
	defer report("a struct on the heap in a loop")
	for range i {
		p.next =
			&box{
				n: *r}
	}
	return i
}

//go:noinline
func stores48(p *box, r *int, i int) int {
	defer report("a map read beside an indexed literal")
	i =
		p.
			m[i] +
			[]int{
				p.
					n}[0]
	return i
}

//go:noinline
func stores49(p *box, r *int, i int) int {
	defer report("a map read beside an indexed literal in an if")
	if i > 0 {
		i =
			p.
				m[i] +
				[]int{
					*r}[0]
	}
	return i
}

//go:noinline
func stores50(p *box, r *int, i int) int {
	defer report("a map read beside an indexed literal in a loop")
	for range i {
		i =
			p.
				m[i] +
				[]int{
					p.
						n}[0]
	}
	return i
}

func main() {
	for _, stores := range []func(*box, *int, int) int{
		stores0,
		stores1,
		stores2,
		stores3,
		stores4,
		stores5,
		stores6,
		stores7,
		stores8,
		stores9,
		stores10,
		stores11,
		stores12,
		stores13,
		stores14,
		stores15,
		stores16,
		stores17,
		stores18,
		stores19,
		stores20,
		stores21,
		stores22,
		stores23,
		stores24,
		stores25,
		stores26,
		stores27,
		stores28,
		stores29,
		stores30,
		stores31,
		stores32,
		stores33,
		stores34,
		stores35,
		stores36,
		stores37,
		stores38,
		stores39,
		stores40,
		stores41,
		stores42,
		stores43,
		stores44,
		stores45,
		stores46,
		stores47,
		stores48,
		stores49,
		stores50,
	} {
		stores(nil, nil, 1)
	}
	stores12(&box{}, nil, 1)
}
