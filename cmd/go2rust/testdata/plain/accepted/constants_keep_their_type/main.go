package main

import (
	"fmt"
	"math"
	"strconv"
)

const (
	low    = -128
	lowest = -(1 << 63)
	width  = 4
	big    = 1 << width << 36
)

type small int8

func bytes(c int8, d int16, s small) {
	fmt.Println(int8(-128)/c, int8(-128)%c, low/c, low%c, int8(-127)/c, int8(-127)%c, (1<<4)%c, -(1<<7)/c)
	fmt.Println(int16(-32768)/d, int16(-32768)%d, -128/d, (10-10)/d, 1<<width/d, int(small(-128)/s), int(small(-128)%s))
}

func words(n int, i int32, l int64) {
	fmt.Println((10-10)/n, (1<<40)/n, -(5-9)/n, -(1<<40)%n, lowest/n, lowest%n, math.MinInt64/n, big/n, big%n)
	fmt.Println(int32(-2147483648)/i, int32(-2147483648)%i, (1<<30)/i, int64(-9223372036854775808)/l, (1<<62)/l, -7/n, 7%n)
}

func whole(u uint8, v uint64, x float64) {
	fmt.Println(uint8(200)/u, (1<<7)/u, (1<<7)%u, uint64(1<<63)/v, (1<<63)%v, (1+2)/x == 0.75, 1e300*10/x > 1e300)
}

func main() {
	bytes(3, 7, 5)
	bytes(-1, -1, -1)
	words(3, 7, 11)
	words(-1, -1, -1)
	whole(7, 10, 4)
	fmt.Println(strconv.Itoa(1<<40), strconv.Itoa(-(1 << 33)), strconv.Itoa(2000000000+2000000000), strconv.Itoa(big), strconv.Itoa(-7), strconv.Itoa(1<<width))
	fmt.Println(math.Sqrt(2+2) == 2, math.Sqrt(1<<40) == 1<<20, math.Abs(-(1.5+2)) == 3.5, math.Floor(-2.5) == -3, math.Sqrt(16) == 4, math.Trunc(7.0/2) == 3)
	fmt.Println(1<<40, -(1 << 33), 1<<width, uint8(1<<7), fmt.Sprintf("%d %d", 1<<40, 1<<width))
	list := []int{1 << 40, 2, 3, 4, 5}
	list[1<<2] = -(1 << 40)
	ages := map[int]int{1 << 40: 1 << 41}
	ages[1<<3] += 1 << 42
	fmt.Println(list[2+1], list[1<<2], ages[1<<40], ages[1<<3])
}
