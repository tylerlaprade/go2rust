package main

import "fmt"

func numbers(a, b, c int) {
	fmt.Println("a + b with c",
		(a+b)+c, a+(b+c), a+b+c,
		(a+b)-c, a+(b-c), a+b-c,
		(a+b)*c, a+(b*c), a+b*c,
		(a+b)/c, a+(b/c), a+b/c,
		(a+b)%c, a+(b%c), a+b%c,
		(a+b)&c, a+(b&c), a+b&c,
		(a+b)|c, a+(b|c), a+b|c,
		(a+b)^c, a+(b^c), a+b^c,
		(a+b)&^c, a+(b&^c), a+b&^c,
		(a+b)<<2, a+(b<<2), a+b<<2,
		(a+b)>>2, a+(b>>2), a+b>>2,
	)
	fmt.Println("a - b with c",
		(a-b)+c, a-(b+c), a-b+c,
		(a-b)-c, a-(b-c), a-b-c,
		(a-b)*c, a-(b*c), a-b*c,
		(a-b)/c, a-(b/c), a-b/c,
		(a-b)%c, a-(b%c), a-b%c,
		(a-b)&c, a-(b&c), a-b&c,
		(a-b)|c, a-(b|c), a-b|c,
		(a-b)^c, a-(b^c), a-b^c,
		(a-b)&^c, a-(b&^c), a-b&^c,
		(a-b)<<2, a-(b<<2), a-b<<2,
		(a-b)>>2, a-(b>>2), a-b>>2,
	)
	fmt.Println("a * b with c",
		(a*b)+c, a*(b+c), a*b+c,
		(a*b)-c, a*(b-c), a*b-c,
		(a*b)*c, a*(b*c), a*b*c,
		(a*b)/c, a*(b/c), a*b/c,
		(a*b)%c, a*(b%c), a*b%c,
		(a*b)&c, a*(b&c), a*b&c,
		(a*b)|c, a*(b|c), a*b|c,
		(a*b)^c, a*(b^c), a*b^c,
		(a*b)&^c, a*(b&^c), a*b&^c,
		(a*b)<<2, a*(b<<2), a*b<<2,
		(a*b)>>2, a*(b>>2), a*b>>2,
	)
	fmt.Println("a / b with c",
		(a/b)+c, a/(b+c), a/b+c,
		(a/b)-c, a/(b-c), a/b-c,
		(a/b)*c, a/(b*c), a/b*c,
		(a/b)/c, a/(b/c), a/b/c,
		(a/b)%c, a/(b%c), a/b%c,
		(a/b)&c, a/(b&c), a/b&c,
		(a/b)|c, a/(b|c), a/b|c,
		(a/b)^c, a/(b^c), a/b^c,
		(a/b)&^c, a/(b&^c), a/b&^c,
		(a/b)<<2, a/(b<<2), a/b<<2,
		(a/b)>>2, a/(b>>2), a/b>>2,
	)
	fmt.Println("a % b with c",
		(a%b)+c, a%(b+c), a%b+c,
		(a%b)-c, a%(b-c), a%b-c,
		(a%b)*c, a%(b*c), a%b*c,
		(a%b)/c, a%(b/c), a%b/c,
		(a%b)%c, a%(b%c), a%b%c,
		(a%b)&c, a%(b&c), a%b&c,
		(a%b)|c, a%(b|c), a%b|c,
		(a%b)^c, a%(b^c), a%b^c,
		(a%b)&^c, a%(b&^c), a%b&^c,
		(a%b)<<2, a%(b<<2), a%b<<2,
		(a%b)>>2, a%(b>>2), a%b>>2,
	)
	fmt.Println("a & b with c",
		(a&b)+c, a&(b+c), a&b+c,
		(a&b)-c, a&(b-c), a&b-c,
		(a&b)*c, a&(b*c), a&b*c,
		(a&b)/c, a&(b/c), a&b/c,
		(a&b)%c, a&(b%c), a&b%c,
		(a&b)&c, a&(b&c), a&b&c,
		(a&b)|c, a&(b|c), a&b|c,
		(a&b)^c, a&(b^c), a&b^c,
		(a&b)&^c, a&(b&^c), a&b&^c,
		(a&b)<<2, a&(b<<2), a&b<<2,
		(a&b)>>2, a&(b>>2), a&b>>2,
	)
	fmt.Println("a | b with c",
		(a|b)+c, a|(b+c), a|b+c,
		(a|b)-c, a|(b-c), a|b-c,
		(a|b)*c, a|(b*c), a|b*c,
		(a|b)/c, a|(b/c), a|b/c,
		(a|b)%c, a|(b%c), a|b%c,
		(a|b)&c, a|(b&c), a|b&c,
		(a|b)|c, a|(b|c), a|b|c,
		(a|b)^c, a|(b^c), a|b^c,
		(a|b)&^c, a|(b&^c), a|b&^c,
		(a|b)<<2, a|(b<<2), a|b<<2,
		(a|b)>>2, a|(b>>2), a|b>>2,
	)
	fmt.Println("a ^ b with c",
		(a^b)+c, a^(b+c), a^b+c,
		(a^b)-c, a^(b-c), a^b-c,
		(a^b)*c, a^(b*c), a^b*c,
		(a^b)/c, a^(b/c), a^b/c,
		(a^b)%c, a^(b%c), a^b%c,
		(a^b)&c, a^(b&c), a^b&c,
		(a^b)|c, a^(b|c), a^b|c,
		(a^b)^c, a^(b^c), a^b^c,
		(a^b)&^c, a^(b&^c), a^b&^c,
		(a^b)<<2, a^(b<<2), a^b<<2,
		(a^b)>>2, a^(b>>2), a^b>>2,
	)
	fmt.Println("a &^ b with c",
		(a&^b)+c, a&^(b+c), a&^b+c,
		(a&^b)-c, a&^(b-c), a&^b-c,
		(a&^b)*c, a&^(b*c), a&^b*c,
		(a&^b)/c, a&^(b/c), a&^b/c,
		(a&^b)%c, a&^(b%c), a&^b%c,
		(a&^b)&c, a&^(b&c), a&^b&c,
		(a&^b)|c, a&^(b|c), a&^b|c,
		(a&^b)^c, a&^(b^c), a&^b^c,
		(a&^b)&^c, a&^(b&^c), a&^b&^c,
		(a&^b)<<2, a&^(b<<2), a&^b<<2,
		(a&^b)>>2, a&^(b>>2), a&^b>>2,
	)
	fmt.Println("a << b with c",
		(a<<3)+c, a<<3+c,
		(a<<3)-c, a<<3-c,
		(a<<3)*c, a<<3*c,
		(a<<3)/c, a<<3/c,
		(a<<3)%c, a<<3%c,
		(a<<3)&c, a<<3&c,
		(a<<3)|c, a<<3|c,
		(a<<3)^c, a<<3^c,
		(a<<3)&^c, a<<3&^c,
		(a<<3)<<2, a<<3<<2,
		(a<<3)>>2, a<<3>>2,
	)
	fmt.Println("a >> b with c",
		(a>>3)+c, a>>3+c,
		(a>>3)-c, a>>3-c,
		(a>>3)*c, a>>3*c,
		(a>>3)/c, a>>3/c,
		(a>>3)%c, a>>3%c,
		(a>>3)&c, a>>3&c,
		(a>>3)|c, a>>3|c,
		(a>>3)^c, a>>3^c,
		(a>>3)&^c, a>>3&^c,
		(a>>3)<<2, a>>3<<2,
		(a>>3)>>2, a>>3>>2,
	)
}

func bytes(a, b, c uint8) {
	fmt.Println("a + b with c",
		(a+b)+c, a+(b+c), a+b+c,
		(a+b)-c, a+(b-c), a+b-c,
		(a+b)*c, a+(b*c), a+b*c,
		(a+b)&c, a+(b&c), a+b&c,
		(a+b)|c, a+(b|c), a+b|c,
		(a+b)^c, a+(b^c), a+b^c,
		(a+b)&^c, a+(b&^c), a+b&^c,
		(a+b)<<2, a+(b<<2), a+b<<2,
		(a+b)>>2, a+(b>>2), a+b>>2,
	)
	fmt.Println("a - b with c",
		(a-b)+c, a-(b+c), a-b+c,
		(a-b)-c, a-(b-c), a-b-c,
		(a-b)*c, a-(b*c), a-b*c,
		(a-b)&c, a-(b&c), a-b&c,
		(a-b)|c, a-(b|c), a-b|c,
		(a-b)^c, a-(b^c), a-b^c,
		(a-b)&^c, a-(b&^c), a-b&^c,
		(a-b)<<2, a-(b<<2), a-b<<2,
		(a-b)>>2, a-(b>>2), a-b>>2,
	)
	fmt.Println("a * b with c",
		(a*b)+c, a*(b+c), a*b+c,
		(a*b)-c, a*(b-c), a*b-c,
		(a*b)*c, a*(b*c), a*b*c,
		(a*b)&c, a*(b&c), a*b&c,
		(a*b)|c, a*(b|c), a*b|c,
		(a*b)^c, a*(b^c), a*b^c,
		(a*b)&^c, a*(b&^c), a*b&^c,
		(a*b)<<2, a*(b<<2), a*b<<2,
		(a*b)>>2, a*(b>>2), a*b>>2,
	)
	fmt.Println("a & b with c",
		(a&b)+c, a&(b+c), a&b+c,
		(a&b)-c, a&(b-c), a&b-c,
		(a&b)*c, a&(b*c), a&b*c,
		(a&b)&c, a&(b&c), a&b&c,
		(a&b)|c, a&(b|c), a&b|c,
		(a&b)^c, a&(b^c), a&b^c,
		(a&b)&^c, a&(b&^c), a&b&^c,
		(a&b)<<2, a&(b<<2), a&b<<2,
		(a&b)>>2, a&(b>>2), a&b>>2,
	)
	fmt.Println("a | b with c",
		(a|b)+c, a|(b+c), a|b+c,
		(a|b)-c, a|(b-c), a|b-c,
		(a|b)*c, a|(b*c), a|b*c,
		(a|b)&c, a|(b&c), a|b&c,
		(a|b)|c, a|(b|c), a|b|c,
		(a|b)^c, a|(b^c), a|b^c,
		(a|b)&^c, a|(b&^c), a|b&^c,
		(a|b)<<2, a|(b<<2), a|b<<2,
		(a|b)>>2, a|(b>>2), a|b>>2,
	)
	fmt.Println("a ^ b with c",
		(a^b)+c, a^(b+c), a^b+c,
		(a^b)-c, a^(b-c), a^b-c,
		(a^b)*c, a^(b*c), a^b*c,
		(a^b)&c, a^(b&c), a^b&c,
		(a^b)|c, a^(b|c), a^b|c,
		(a^b)^c, a^(b^c), a^b^c,
		(a^b)&^c, a^(b&^c), a^b&^c,
		(a^b)<<2, a^(b<<2), a^b<<2,
		(a^b)>>2, a^(b>>2), a^b>>2,
	)
	fmt.Println("a &^ b with c",
		(a&^b)+c, a&^(b+c), a&^b+c,
		(a&^b)-c, a&^(b-c), a&^b-c,
		(a&^b)*c, a&^(b*c), a&^b*c,
		(a&^b)&c, a&^(b&c), a&^b&c,
		(a&^b)|c, a&^(b|c), a&^b|c,
		(a&^b)^c, a&^(b^c), a&^b^c,
		(a&^b)&^c, a&^(b&^c), a&^b&^c,
		(a&^b)<<2, a&^(b<<2), a&^b<<2,
		(a&^b)>>2, a&^(b>>2), a&^b>>2,
	)
	fmt.Println("a << b with c",
		(a<<3)+c, a<<3+c,
		(a<<3)-c, a<<3-c,
		(a<<3)*c, a<<3*c,
		(a<<3)&c, a<<3&c,
		(a<<3)|c, a<<3|c,
		(a<<3)^c, a<<3^c,
		(a<<3)&^c, a<<3&^c,
		(a<<3)<<2, a<<3<<2,
		(a<<3)>>2, a<<3>>2,
	)
	fmt.Println("a >> b with c",
		(a>>3)+c, a>>3+c,
		(a>>3)-c, a>>3-c,
		(a>>3)*c, a>>3*c,
		(a>>3)&c, a>>3&c,
		(a>>3)|c, a>>3|c,
		(a>>3)^c, a>>3^c,
		(a>>3)&^c, a>>3&^c,
		(a>>3)<<2, a>>3<<2,
		(a>>3)>>2, a>>3>>2,
	)
}

func compared(a, b, c int, p, q bool) {
	fmt.Println("compared by ==",
		a+b == c, a == b+c,
		a-b == c, a == b-c,
		a*b == c, a == b*c,
		a&b == c, a == b&c,
		a|b == c, a == b|c,
		a^b == c, a == b^c,
		a&^b == c, a == b&^c,
		a<<3 == c, a == b<<2,
		p == (a == b), (a == b) != q, a == b && p, p || a == b, !(a == b) || q && p,
	)
	fmt.Println("compared by !=",
		a+b != c, a != b+c,
		a-b != c, a != b-c,
		a*b != c, a != b*c,
		a&b != c, a != b&c,
		a|b != c, a != b|c,
		a^b != c, a != b^c,
		a&^b != c, a != b&^c,
		a<<3 != c, a != b<<2,
		p == (a != b), (a != b) != q, a != b && p, p || a != b, !(a != b) || q && p,
	)
	fmt.Println("compared by <",
		a+b < c, a < b+c,
		a-b < c, a < b-c,
		a*b < c, a < b*c,
		a&b < c, a < b&c,
		a|b < c, a < b|c,
		a^b < c, a < b^c,
		a&^b < c, a < b&^c,
		a<<3 < c, a < b<<2,
		p == (a < b), (a < b) != q, a < b && p, p || a < b, !(a < b) || q && p,
	)
	fmt.Println("compared by <=",
		a+b <= c, a <= b+c,
		a-b <= c, a <= b-c,
		a*b <= c, a <= b*c,
		a&b <= c, a <= b&c,
		a|b <= c, a <= b|c,
		a^b <= c, a <= b^c,
		a&^b <= c, a <= b&^c,
		a<<3 <= c, a <= b<<2,
		p == (a <= b), (a <= b) != q, a <= b && p, p || a <= b, !(a <= b) || q && p,
	)
	fmt.Println("compared by >",
		a+b > c, a > b+c,
		a-b > c, a > b-c,
		a*b > c, a > b*c,
		a&b > c, a > b&c,
		a|b > c, a > b|c,
		a^b > c, a > b^c,
		a&^b > c, a > b&^c,
		a<<3 > c, a > b<<2,
		p == (a > b), (a > b) != q, a > b && p, p || a > b, !(a > b) || q && p,
	)
	fmt.Println("compared by >=",
		a+b >= c, a >= b+c,
		a-b >= c, a >= b-c,
		a*b >= c, a >= b*c,
		a&b >= c, a >= b&c,
		a|b >= c, a >= b|c,
		a^b >= c, a >= b^c,
		a&^b >= c, a >= b&^c,
		a<<3 >= c, a >= b<<2,
		p == (a >= b), (a >= b) != q, a >= b && p, p || a >= b, !(a >= b) || q && p,
	)
	fmt.Println("both",
		p && q || a < b, p && (q || a < b), (p || q) && a > b, p || q && a > b, (p == q) == (a == b), p == q == p,
		!p && !q, !(p && q), p && !(q || p),
	)
}

func casts(a int, b int32, c uint8, s []byte) {
	fmt.Println(int(b) < a, a < int(b), a+int(b) < a, a*int(c) < a+int(b), int(c)<<1 < a, int64(a) < int64(b)+1)
	fmt.Println(s[0] < 'z', 'a' < s[0], rune(s[0]) < 'z', 'a'+b < 'z', b+'a' < 'z', b-'a' > 'z', 'a' < b+1)
	fmt.Println(-a+int(b), -(a + int(b)), a - -a, a-(-a), ^a&int(c), ^(a & int(c)), 5-(3-a), 10-a-2)
}

func floats(x, y, z float64, s, t string) {
	sum, rest, less := x+y, y+z, y-z
	product, scaled, ratio, part := x*y, y*z, x/y, y/z
	fmt.Println((x+y)+z == sum+z, x+(y+z) == x+rest, x+y+z == sum+z, x-(y-z) == x-less, x*y+z == product+z)
	fmt.Println(x*(y+z) == x*rest, x/y*z == ratio*z, x/(y*z) == x/scaled, x*y/z == product/z, x*(y/z) == x*part)
	fmt.Println(sum+z == x+rest, x/y*z < x/(y*z), x-y-z < x-(y-z))
	fmt.Println((s+t)+s, s+(t+s), s+t == t+s, s+t < t+s, len(s+t)+1)
}

func conditions(list []int, n int) string {
	switch {
	case n == 7 && len(list) == 0, n == 8:
		return "listed"
	case (n+1)*2 == 20:
		return "computed"
	case len(list) > 0 && list[0]*2+1 == n:
		return "indexed"
	}
	return "none"
}

func main() {
	for _, v := range [][]int{{9, 7, 2}, {-100, 13, 3}, {4099, 11, 2}} {
		numbers(v[0], v[1], v[2])
		compared(v[0], v[1], v[2], v[0] > 0, v[1] > 3)
	}
	bytes(250, 7, 3)
	bytes(1, 2, 5)
	casts(300, -7, 200, []byte{104, 101})
	floats(0.1, 0.2, 0.3, "ab", "ba")
	fmt.Println(conditions(nil, 7), conditions(nil, 9), conditions([]int{3}, 7), conditions(nil, 4))
	sum, i := 1, 3
	sum += i*2 - (i - 1)
	sum -= sum % (i + 2)
	sum &^= 1 | i
	sum = sum*2 + (i + 1)
	list := []int{1, 2, 3}
	fmt.Println(sum, -(-i), list[i-(1+1)])
}
