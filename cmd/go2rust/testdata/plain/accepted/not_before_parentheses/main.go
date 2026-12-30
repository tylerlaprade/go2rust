package main

import "fmt"

func compare(a, b, c int, s, t string, p, q bool) {
	fmt.Println(!(p || q) == q, !(a < b) != p, !(s+t < t), p == !(q && a < b), !(s+t > "ab") == (t+s > s))
	fmt.Println(^(a+b) > c, c > ^(a+b), c+^(a+b) > a, a*^(b-c) <= b, (^(a + b)) >= c, ^(a&b)+c, -(a+b) < c, ^(a+b)/7, ^(a+b)<<2)
	if !(a > b) && !(s+t == "ab") || !(p) {
		fmt.Println("if")
	}
	x := !(p && q) == (s+t < t+s)
	for !(a > 3) == !p {
		a += 2
		p = !(p || a > 9)
	}
	fmt.Println(a, p, x, len(s+t) > ^(b-c), fmt.Sprintf("%d", a) < s+t)
}

func main() {
	compare(1, 2, 3, "a", "b", true, false)
	compare(-9, 2, 6, "b", "a", false, false)
	compare(2, 2, -5, "", "ab", false, true)
}
