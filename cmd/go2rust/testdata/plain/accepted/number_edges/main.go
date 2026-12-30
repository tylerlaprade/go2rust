package main

import (
	"fmt"
	"math"
	"strconv"
)

const low int8 = -128
const k = 3

func small(c int8, u uint8) {
	fmt.Println(int8(-128)/c, -128/c, low/c, -(1<<7)/c, int8(-128)%c, -128%c, low%c, -(1<<7)%c)
	fmt.Println((10-10)/c, (1<<4)%c, -(5-9)/c, (1<<2|3)/c, 1<<k/c, (1<<4)%u, (1<<2|3)/u, 1<<k%u)
}

func whole(n int, x int64) {
	fmt.Println((10-10)/n, (1<<4)%n, -(5-9)/n, (1<<2|3)/n, 1<<k/n, (-9223372036854775808)/n, math.MinInt64%x)
}

func floats(x float64, y float32) {
	fmt.Println(math.Sqrt(1<<40) == 1048576, math.Abs(-(1<<40)) > x, math.Floor(1.5+2) == 3, math.Ceil(-(1.5+2)) == -3, math.Trunc(1e12) == 1e12, math.Floor(1/x) == 0, math.Abs(-1/x) < 1)
	fmt.Println(math.Sqrt(1.5e12) > x, math.Floor(1.5e+12) > x, math.Sqrt(1e-7) < x, x*1e30 > 1.5e29, x/1e-30 > 1e-9, y*1e20 > 1.5e10, x < 1e100, 1e-300 < x, x+1.5e-7 > x)
	a := 1.5e12
	b := 2.5e-9
	a += 1e21
	fmt.Println(a > b, a*b > x)
}

func main() {
	small(-1, 3)
	small(3, 200)
	whole(-1, -1)
	whole(7, 5)
	floats(2.5, 2.5)
	fmt.Println(strconv.Itoa(1<<40), strconv.Itoa(-(1 << 33)), strconv.Itoa(2000000000+2000000000), strconv.Itoa(1<<40|1), strconv.Itoa((1<<40)>>3))
	ages := map[int]int{1 << 40: 1, 5: 2}
	ages[1<<40]++
	ages[1<<40|1] += 4
	list := []int{1, 2, 3, 4, 5}
	array := [5]int{1, 2, 3, 4, 5}
	fmt.Println(ages[1<<40], ages[1<<40|1], ages[2+3], list[1+2], array[1<<1], list[k-1])
	list[k-1] += 7
	fmt.Println(list[2])
}
