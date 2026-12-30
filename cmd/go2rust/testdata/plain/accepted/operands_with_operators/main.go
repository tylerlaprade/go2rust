package main

import (
	"fmt"
	"math"
	"strconv"
	"strings"
)

func shifts(a, b int, c byte) {
	fmt.Println((a|b)<<3, (a^b)>>1, (a&b)<<2, (a+b)<<2, (a-b)>>1, -a<<2, ^a>>1, a<<2<<1, a<<2+b)
	fmt.Println(int(c)<<6|int(c&63), rune(c&31)<<6|rune(c&63), int(c>>4), int(c)>>4, c<<1>>1, int(c&31)<<2|b)
	x := a | b<<2
	x |= (a ^ b) << 2
	fmt.Println(x, a<<2 < b, a < b<<2, int(c)<<2 < b, int(c)-1 < b)
}

func divisions(a, b, n int, c byte) {
	fmt.Println((a+b)/7, (a-b)%7, (a|b)/7, 100/(a+b), 100%(a|b), 7/(a-b), -a/7, -(a / 7), (a+b)*3/7)
	fmt.Println(int(c)/7, int(c)%7, 100/int(c), a/7/2, a/(7*2), (a<<1)/7, a/7+b%7, a*(b/7), a-(b-n)/7)
	if n != 0 {
		fmt.Println((a+b)/n, (a-b)%n, (a|b)/n, (a^b)%n, a/n/n, a/(n+1), a%(n|1), -a/n, int(c)/n, a*(b%n))
	}
	for d := 1; d < 4; d++ {
		fmt.Println((a+b)/d, (a-b)%d, (a|b)/d, a-(b+n)/d)
	}
	x := a + b
	x /= n + 1
	x %= n | 4
	fmt.Println(x, (a+b)/(n+1) < b, a < (a+b)/7)
}

func calls(x, y float64, a, b int, s, t string) {
	fmt.Println(math.Sqrt(x+y) > 2, math.Abs(x-y) > 2, math.Floor(-x*y) < 0, math.Abs(-x) == x, -math.Abs(x) == x)
	fmt.Println(strconv.Itoa(a+b), strconv.Itoa(-a), strconv.Itoa(a|b)+s)
	fmt.Println(strings.Contains(s+t, t+"o"), strings.HasPrefix(s+t, s), strings.TrimSpace(s+" "+t+" "), len(s+t))
}

func main() {
	shifts(12, 5, 0xc3)
	divisions(29, 13, 3, 0xc3)
	calls(2.5, 7.25, 40, 9, "go", "to")
	list := []int{1, 2, 3, 4, 5, 6, 7, 8}
	i, j := 6, 5
	fmt.Println(list[i-j], list[(i|j)>>1], list[(i+j)/3])
	fmt.Println(len(list)<<1, len(list)>>1, len("go")<<3, len(list)/3, 100/len(list), len(list)<<1 < i)
	ages := map[int]int{3: 1}
	ages[(i+j)/3] += (i | j) << 1
	ages[i|j] = (i ^ j) << 2
	fmt.Println(ages[3], ages[(i+1)|j])
}
