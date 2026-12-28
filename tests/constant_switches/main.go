package main

import (
	"fmt"
	"math"

	"constant_switches/codes"
)

const (
	low  = 3
	high = low * 2
	op   = '+'
)

const huge uint64 = math.MaxUint64

type level int

type point struct {
	kind byte
	x, y int
}

// apply runs one operation.
func apply(o byte, l, r int) int {
	switch o {
	// The two that can't go wrong.
	case '+':
		return l + r // the sum
	case '-':
		// Order matters here.
		return l - r
	case '*': // twice or more
		return l * r
	case '/', '%':
		if r == 0 {
			return -1
		}
		return l / r
	}
	panic(fmt.Sprint("bad operation ", string(rune(o))))
}

func name(n int) string {
	switch n {
	default:
		return "other"
	case codes.Start:
		return "start"
	case codes.Stop, codes.Pause:
		return "stop"
	case low:
		return "low"
	case high, low + 1:
		return "high"
	case -1:
		return "minus"
	case math.MinInt64:
		return "least"
	}
}

func runes(r rune) int {
	switch r {
	case op:
		return 1
	case 'x', 0x10:
		return 2
	}
	return 3
}

func order(l level) string {
	switch l {
	case 1:
		return "one"
	case low:
		return "three"
	}
	return "many"
}

func falls(n int) (s string) {
	switch n {
	case 1:
		s += "one "
		fallthrough
	case 2:
		s += "two"
	default:
		s += "rest"
	}
	return
}

var calls int

func next() int {
	calls++
	return calls
}

func sizes(a int8, b uint16, c uint64, d uintptr) (n int) {
	switch a {
	case -128:
		n++
	case 127:
		n += 2
	}
	switch b {
	case codes.Wide:
		n += 10
	case 1.0, 2:
		n += 20
	}
	switch c {
	case huge:
		n += 100
	case 1 << 63:
		n += 200
	}
	switch d {
	case 'a':
		n += 1000
	}
	return n
}

func loops() int {
	total := 0
	low := 9
loop:
	for i := 0; ; i++ {
		switch k := i % 5; k {
		case 0:
			continue
		case 1:
			if i > 5 {
				break
			}
			total += low
		case 2:
			total += 100
			k = 7
			total += k
		case 3:
		case 4:
			if i > 9 {
				break loop
			}
		}
		total++
	}
	return total
}

func deferred(n int) (s string) {
	defer func() {
		if e := recover(); e != nil {
			s = fmt.Sprint(s, " after ", e)
		}
	}()
	switch n {
	case 1:
		return "first"
	case 2:
		s = "second"
		panic("a panic")
	}
	return "last"
}

func every(b byte) int {
	n := 0
	switch (point{kind: b}).kind {
	case 0:
		n = 1
	case 255:
		n = 2
	}
	switch p := (&point{b, 1, 2}); p.kind {
	case 'k':
		p.kind = 'l'
		n += int(p.kind)
	}
	return n
}

func main() {
	fmt.Println(apply('+', 5, 3), apply('-', 5, 3), apply('*', 5, 3), apply('/', 5, 3), apply('%', 5, 0))
	for _, n := range []int{0, 1, 2, 3, 4, 5, 6, -1, math.MinInt64} {
		fmt.Print(name(n), " ")
	}
	fmt.Println()
	fmt.Println(runes('+'), runes('x'), runes(16), runes('y'), order(1), order(3), order(4))
	fmt.Println(falls(1), falls(2), falls(3))

	switch next() {
	case 1:
		switch next() {
		case 1:
			fmt.Println("again")
		case 2:
			fmt.Println("once")
		}
	case 2:
		fmt.Println("twice")
	}
	switch next() {
	}
	switch next() {
	default:
		fmt.Println("calls", calls)
	}
	fmt.Println(sizes(-128, 40000, math.MaxUint64, 97), sizes(127, 2, 1<<63, 0), sizes(0, 0, 0, 0))
	fmt.Println(loops(), deferred(1), deferred(2), deferred(3))
	fmt.Println(every(0), every(255), every('k'))
	defer func() {
		fmt.Println(recover())
	}()
	apply('?', 1, 2)
}
