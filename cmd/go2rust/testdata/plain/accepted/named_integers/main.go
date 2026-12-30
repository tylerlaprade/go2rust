package main

import "fmt"

type level int8
type mask uint16

const top level = -1

func f(a, b level, m, n mask, l int) {
	fmt.Println(int(a+b), int(a-b), int(a*b), int(a<<1), int(a>>7), int(-a), int(^a), int(a&^b), int((a+b)<<1), a < b)
	if b != 0 {
		fmt.Println(int(a/b), int(a%b), int(a/top), int(7/b))
	}
	fmt.Println(int(m/(n|1)), int(m<<3>>1), int(m^n), int(mask(l)<<2), uint8(m), int(level(m)))
	a += b
	m <<= 2
	a++
	fmt.Println(int(a), int(m))
}

func main() {
	list := []int{1, 2, 3}
	f(-128, -1, 65535, 3, len(list))
	f(127, 3, 0, 65535, len(list))
	fmt.Println(int(level(len(list)) << 1))
}
