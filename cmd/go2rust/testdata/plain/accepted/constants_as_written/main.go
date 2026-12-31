package main

import "fmt"

const (
	limit  = 60
	half   = limit / 2
	mask   = 1<<4 | 3
	dot    = '.'
	next   = dot + 1
	width  = 8
	top    = 1 << (width - 1)
	hidden = 7
	twice  = hidden * 2
)

const (
	small int8   = -128
	low   uint8  = 1<<3 - 1
	bits  uint64 = 1<<63 | low64
	low64 uint64 = 0xff
	flip         = ^mask
	most         = 1<<63 - 1
	least        = -1 << 63
	big          = 1 << 40 >> 38
	none         = 1 << 0
	quart        = 10.0 / 4
	whole int    = 2.5 * 4
)

const (
	first = 1 << iota
	second
	third
)

type level int

const high level = 3 + 2

func scale(n int) int { return n*half - limit/7 }

func wide(n int64) int64 { return n + 3*1000 + int64(half) }

func main() {
	for i := 0; i < limit*2; i += half {
		if i&mask != 0 {
			fmt.Println(i, i&(limit-1), i|1<<2)
		}
	}
	list := make([]int, width*2)
	list[width-1] = half + 1
	for i := 0; i < width; i++ {
		list[i] += i % (width / 2)
	}
	fmt.Println(len(list), list[width-1], list[2*3], list[0])
	fmt.Println(scale(2), wide(4), dot, next, top, twice)
	s := small + 1
	l := low &^ 2
	b := bits - 1
	fmt.Println(s, l, b, flip+0, most-1, least+1, big, none, quart, whole+1)
	fmt.Println(first|third, second, int(high), int(high*2-1))
	x := 5
	fmt.Println(x-(limit-half), x-limit-half, x*(limit/half), x*limit/half, x/(limit%7), -limit+x, x<<(width-6))
	var c byte = 'a'
	fmt.Println(c+('b'-'a'), c == 'a'+0, limit > half, uint8(limit)+c)
	const local = limit + half
	y := local * 2
	y -= local - 1
	fmt.Println(y, -7/2*limit, -7%4+limit, (limit-1)&^3, limit^half)
}
