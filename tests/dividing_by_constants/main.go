package main

import "fmt"

type count int

type tally struct{ total uint64 }

func remainder[T int | int64 | uint64](x T) T { return x % 7 }

func signed(x int) {
	fmt.Println(x, x/3, x%3, x/7, x%7, x/10, x%10, x/26, x%26)
	fmt.Println(x/-7, x%-7, x/8, x%8, x/1, x%1)
	fmt.Println(x/641, x%641, x/1000000007, x%1000000007, x/4294967295, x%4294967295, x/4294967297, x%4294967297)
}

func unsigned(x uint64) {
	fmt.Println(x, x/3, x%3, x/7, x%7, x/10, x%10, x/26, x%26)
	fmt.Println(x/8, x%8, x/1, x%1, x/4294967295, x%4294967295, x/4294967297, x%4294967297)
	fmt.Println(uint(x)%7, uintptr(x)/7, int64(x)%7)
}

func main() {
	for _, x := range []int{0, 1, 6, 7, 8, -1, -7, -17, 1<<31 - 1, 1 << 31, -1 << 31, 1<<32 - 1, 1 << 32, 1<<32 + 1, 1<<63 - 1, -1 << 63} {
		signed(x)
	}
	for _, x := range []uint64{0, 6, 7, 1<<32 - 1, 1 << 32, 1<<63 - 1, 1 << 63, 1<<64 - 1} {
		unsigned(x)
	}
	fmt.Println(remainder(-100), remainder(int64(100)), remainder(uint64(1)<<40))
	small, byteSized := int32(-100), uint8(250)
	fmt.Println(small%7, small/7, byteSized%7, byteSized/7)
	named := count(-100)
	fmt.Println(named%7, named/7)
	named %= 7
	fmt.Println(named)
	t := &tally{total: 1<<40 + 5}
	t.total /= 7
	fmt.Println(t.total)
	t.total %= 10
	fmt.Println(t.total)
	totals := map[string]int{"a": 1000}
	totals["a"] /= 7
	fmt.Println(totals)
	totals["a"] %= 7
	fmt.Println(totals)
}
