package main

import (
	"fmt"
	"math"
	"time"

	"constants_computed_as_go_computes_them/sizes"
)

type Flags uint8

type Level int16

const (
	Read Flags = 1 << iota
	Write
	Run
	All = Read | Write | Run
)

const (
	KB = 1 << (10 * (iota + 1))
	MB
)

const (
	Limit           = 60 * 60 * 24
	Timeout         = 3*time.Hour + 30*time.Minute
	Half            = Limit / 2
	Rest            = Limit % 7
	Big             = 1 << 62
	Huge            = 1 << 100
	FromHuge        = Huge >> 98
	Low      Level  = -5
	Lower           = Low*2 - 1
	Mask     uint16 = 0xff00 &^ 0x0f00
	Inverse         = ^Mask
	Ratio           = 7 / 2.0
	Third           = 10 / 3
	Letter          = 'a' + 2
	Digit    byte   = '0' + 7
	Shifted  int32  = 1 << sizes.Bits
	Pages           = sizes.Page * 3
	Count    uint   = 2
	Wide            = 4 << (^uintptr(0) >> 63)
	Narrow          = 1 << (5_000_000_000/1_000_000_000 + 1)
)

func kind(v any) string { return fmt.Sprintf("%T %v", v, v) }

func double(d time.Duration) time.Duration { return d * 2 }

func small(b int8, w uint64) (int8, uint64) { return b, w }

func classify(n int) string {
	switch n {
	case Limit * 2:
		return "two days"
	case 1 << 4, 5 - 8:
		return "sixteen or minus three"
	case 'a' - 'A':
		return "thirty-two"
	}
	return "other"
}

func weekday(d time.Duration) string {
	switch d {
	case 24 * time.Hour:
		return "a day"
	case 7 * 24 * time.Hour:
		return "a week"
	}
	return "other"
}

func generic[T ~int8 | ~int64](v T) T { return v + 3*4 - 1 }

func main() {
	fmt.Println(Read, Write, Run, All, KB, MB, Limit, Timeout, Half, Rest, Big, FromHuge)
	fmt.Println(Low, Lower, Mask, Inverse, Ratio, Third, Letter, Digit, Shifted, Pages, Wide, Narrow)

	a := 60 * 60
	b := 1 << 20
	c := 10 - 4*2
	d := (1 + 2) * 3
	e := 1 - (2 - 3)
	f := -Limit
	g := ^Limit
	h := 7*24*time.Hour - time.Second
	i := time.Duration(5) * time.Second
	j := -time.Minute
	k := 1<<3 + 1
	l := 1 << (3 + 1)
	m := 6 &^ 3 * 2
	n := 5&3 == 1
	o := 1 | 6 ^ 3&2
	p := math.MaxInt64 - 1
	q := math.MinInt64 + 1
	r := -7 / 2
	s := -7 % 3
	t := (1 << 40) >> 38
	fmt.Println(a, b, c, d, e, f, g, h, i, j, k, l, m, n, o, p, q, r, s, t)

	var u8 uint8 = 255 - 5
	var u8s uint8 = 1 << 7
	var i8 int8 = -100 - 28
	var i32 int32 = math.MaxInt32 - 1
	var u32 uint32 = 1<<32 - 1
	var u64 uint64 = 1<<64 - 1
	var u64b uint64 = math.MaxUint64 - 5
	var f64 float64 = 3 * 4
	var third float64 = 10 / 3
	var r32 rune = 'z' - 'a' + 1
	var by byte = 'a' + 'b' - 'a'
	var up uintptr = 4 * 8
	var fl Flags = Read | 4
	var no = ^Read
	var none Flags = All &^ All
	var gone = 1 >> 70
	var far uint8 = 256 >> 4
	fmt.Println(u8, u8s, i8, i32, u32, u64, u64b, f64, third, r32, by, up, fl, no, none, gone, far)

	fmt.Println(kind(60*60), kind(1<<40), kind(2*time.Second), kind(Read|Write), kind('a'+1), kind(int8(3)*4), kind(uint16(1)<<15), kind(sizes.Page/2), kind(sizes.Word*2))
	fmt.Println(double(90*time.Second), double(time.Second/4), (2 * time.Hour).Minutes(), (Read | Run).String())
	fmt.Println(small(5*-3, 1<<sizes.Bits))
	fmt.Println(int64(3*time.Second), float64(time.Second/time.Millisecond), int64(Limit*2), uint8(2*3), Level(4*5)+Low)

	x := 7
	w := Write
	y := time.Duration(x)
	fmt.Println(x+2*3, x*(2+3), 100*2-x, x<<(1+1), 1<<x+3, x < 2*4, 3*3 > x, x&(1<<2-1), -(2*3)-x, 2*x+Limit*2)
	fmt.Println(y*time.Second+2*time.Minute, 3*time.Hour-y, w|Read|Run, w&^(Read|Write), w<<(1+2), y < 2*time.Second)
	x += 5 * 5
	w |= Read | Run
	y -= 2 * time.Second
	x <<= Count - 1
	fmt.Println(x, w, y)

	arr := [2 * 3]int{1: 5, 2 + 3: 9}
	sl := make([]int, 2*2, 4*4)
	sl[4-1] = 2 * 8
	arr[1+1]++
	fmt.Println(arr, arr[2+3], sl, sl[1*3], len(sl[1:1+2]), "abcdef"[1+1], cap(sl[:3-1]))
	mp := map[time.Duration]int{2 * time.Second: 1 + 1}
	fmt.Println(mp[2*time.Second], mp[time.Second*2]+1)
	for i := 2 - 2; i < 2*2; i += 3 - 1 {
		fmt.Print(i, " ")
	}
	for i := range 2 * 2 {
		fmt.Print(i, " ")
	}
	fmt.Println(classify(172800), classify(16), classify(-3), classify(32), classify(1))
	fmt.Println(weekday(24*time.Hour), weekday(7*24*time.Hour), weekday(1))
	fmt.Println(generic(int8(1)), generic(time.Duration(5)))
	ch := make(chan int64, 1+1)
	ch <- 3 * 1_000
	fmt.Println(<-ch, min(2*3, x), max(2*time.Second, y), 0x10*2, 1e3*2, 'x'-'a'+'A')
	pairs()
	const local = 5 * time.Second
	fmt.Println(local, 2*local, local+time.Second)
}

func (f Flags) String() string { return fmt.Sprintf("Flags(%03b)", uint8(f)) }
