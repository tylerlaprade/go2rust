package main

import "fmt"

type Bits uint8

type point struct{ x, y int }

func bits(a, b, c int) {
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
		(a+b)<<c, a+(b<<c), a+b<<c,
		(a+b)>>c, a+(b>>c), a+b>>c,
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
		(a-b)<<c, a-(b<<c), a-b<<c,
		(a-b)>>c, a-(b>>c), a-b>>c,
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
		(a*b)<<c, a*(b<<c), a*b<<c,
		(a*b)>>c, a*(b>>c), a*b>>c,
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
		(a/b)<<c, a/(b<<c), a/b<<c,
		(a/b)>>c, a/(b>>c), a/b>>c,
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
		(a%b)<<c, a%(b<<c), a%b<<c,
		(a%b)>>c, a%(b>>c), a%b>>c,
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
		(a&b)<<c, a&(b<<c), a&b<<c,
		(a&b)>>c, a&(b>>c), a&b>>c,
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
		(a|b)<<c, a|(b<<c), a|b<<c,
		(a|b)>>c, a|(b>>c), a|b>>c,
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
		(a^b)<<c, a^(b<<c), a^b<<c,
		(a^b)>>c, a^(b>>c), a^b>>c,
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
		(a&^b)<<c, a&^(b<<c), a&^b<<c,
		(a&^b)>>c, a&^(b>>c), a&^b>>c,
	)
	fmt.Println("a << b with c",
		(a<<b)+c, a<<(b+c), a<<b+c,
		(a<<b)-c, a<<(b-c), a<<b-c,
		(a<<b)*c, a<<(b*c), a<<b*c,
		(a<<b)/c, a<<(b/c), a<<b/c,
		(a<<b)%c, a<<(b%c), a<<b%c,
		(a<<b)&c, a<<(b&c), a<<b&c,
		(a<<b)|c, a<<(b|c), a<<b|c,
		(a<<b)^c, a<<(b^c), a<<b^c,
		(a<<b)&^c, a<<(b&^c), a<<b&^c,
		(a<<b)<<c, a<<(b<<c), a<<b<<c,
		(a<<b)>>c, a<<(b>>c), a<<b>>c,
	)
	fmt.Println("a >> b with c",
		(a>>b)+c, a>>(b+c), a>>b+c,
		(a>>b)-c, a>>(b-c), a>>b-c,
		(a>>b)*c, a>>(b*c), a>>b*c,
		(a>>b)/c, a>>(b/c), a>>b/c,
		(a>>b)%c, a>>(b%c), a>>b%c,
		(a>>b)&c, a>>(b&c), a>>b&c,
		(a>>b)|c, a>>(b|c), a>>b|c,
		(a>>b)^c, a>>(b^c), a>>b^c,
		(a>>b)&^c, a>>(b&^c), a>>b&^c,
		(a>>b)<<c, a>>(b<<c), a>>b<<c,
		(a>>b)>>c, a>>(b>>c), a>>b>>c,
	)
}

func named(a, b, c Bits) {
	fmt.Println("a + b with c, wrapping",
		(a+b)+c, a+(b+c), a+b+c,
		(a+b)-c, a+(b-c), a+b-c,
		(a+b)*c, a+(b*c), a+b*c,
		(a+b)&c, a+(b&c), a+b&c,
		(a+b)|c, a+(b|c), a+b|c,
		(a+b)^c, a+(b^c), a+b^c,
		(a+b)&^c, a+(b&^c), a+b&^c,
		(a+b)<<c, a+(b<<c), a+b<<c,
		(a+b)>>c, a+(b>>c), a+b>>c,
	)
	fmt.Println("a - b with c, wrapping",
		(a-b)+c, a-(b+c), a-b+c,
		(a-b)-c, a-(b-c), a-b-c,
		(a-b)*c, a-(b*c), a-b*c,
		(a-b)&c, a-(b&c), a-b&c,
		(a-b)|c, a-(b|c), a-b|c,
		(a-b)^c, a-(b^c), a-b^c,
		(a-b)&^c, a-(b&^c), a-b&^c,
		(a-b)<<c, a-(b<<c), a-b<<c,
		(a-b)>>c, a-(b>>c), a-b>>c,
	)
	fmt.Println("a * b with c, wrapping",
		(a*b)+c, a*(b+c), a*b+c,
		(a*b)-c, a*(b-c), a*b-c,
		(a*b)*c, a*(b*c), a*b*c,
		(a*b)&c, a*(b&c), a*b&c,
		(a*b)|c, a*(b|c), a*b|c,
		(a*b)^c, a*(b^c), a*b^c,
		(a*b)&^c, a*(b&^c), a*b&^c,
		(a*b)<<c, a*(b<<c), a*b<<c,
		(a*b)>>c, a*(b>>c), a*b>>c,
	)
	fmt.Println("a / b with c, wrapping")
	fmt.Println("a % b with c, wrapping")
	fmt.Println("a & b with c, wrapping",
		(a&b)+c, a&(b+c), a&b+c,
		(a&b)-c, a&(b-c), a&b-c,
		(a&b)*c, a&(b*c), a&b*c,
		(a&b)&c, a&(b&c), a&b&c,
		(a&b)|c, a&(b|c), a&b|c,
		(a&b)^c, a&(b^c), a&b^c,
		(a&b)&^c, a&(b&^c), a&b&^c,
		(a&b)<<c, a&(b<<c), a&b<<c,
		(a&b)>>c, a&(b>>c), a&b>>c,
	)
	fmt.Println("a | b with c, wrapping",
		(a|b)+c, a|(b+c), a|b+c,
		(a|b)-c, a|(b-c), a|b-c,
		(a|b)*c, a|(b*c), a|b*c,
		(a|b)&c, a|(b&c), a|b&c,
		(a|b)|c, a|(b|c), a|b|c,
		(a|b)^c, a|(b^c), a|b^c,
		(a|b)&^c, a|(b&^c), a|b&^c,
		(a|b)<<c, a|(b<<c), a|b<<c,
		(a|b)>>c, a|(b>>c), a|b>>c,
	)
	fmt.Println("a ^ b with c, wrapping",
		(a^b)+c, a^(b+c), a^b+c,
		(a^b)-c, a^(b-c), a^b-c,
		(a^b)*c, a^(b*c), a^b*c,
		(a^b)&c, a^(b&c), a^b&c,
		(a^b)|c, a^(b|c), a^b|c,
		(a^b)^c, a^(b^c), a^b^c,
		(a^b)&^c, a^(b&^c), a^b&^c,
		(a^b)<<c, a^(b<<c), a^b<<c,
		(a^b)>>c, a^(b>>c), a^b>>c,
	)
	fmt.Println("a &^ b with c, wrapping",
		(a&^b)+c, a&^(b+c), a&^b+c,
		(a&^b)-c, a&^(b-c), a&^b-c,
		(a&^b)*c, a&^(b*c), a&^b*c,
		(a&^b)&c, a&^(b&c), a&^b&c,
		(a&^b)|c, a&^(b|c), a&^b|c,
		(a&^b)^c, a&^(b^c), a&^b^c,
		(a&^b)&^c, a&^(b&^c), a&^b&^c,
		(a&^b)<<c, a&^(b<<c), a&^b<<c,
		(a&^b)>>c, a&^(b>>c), a&^b>>c,
	)
	fmt.Println("a << b with c, wrapping",
		(a<<b)+c, a<<(b+c), a<<b+c,
		(a<<b)-c, a<<(b-c), a<<b-c,
		(a<<b)*c, a<<(b*c), a<<b*c,
		(a<<b)&c, a<<(b&c), a<<b&c,
		(a<<b)|c, a<<(b|c), a<<b|c,
		(a<<b)^c, a<<(b^c), a<<b^c,
		(a<<b)&^c, a<<(b&^c), a<<b&^c,
		(a<<b)<<c, a<<(b<<c), a<<b<<c,
		(a<<b)>>c, a<<(b>>c), a<<b>>c,
	)
	fmt.Println("a >> b with c, wrapping",
		(a>>b)+c, a>>(b+c), a>>b+c,
		(a>>b)-c, a>>(b-c), a>>b-c,
		(a>>b)*c, a>>(b*c), a>>b*c,
		(a>>b)&c, a>>(b&c), a>>b&c,
		(a>>b)|c, a>>(b|c), a>>b|c,
		(a>>b)^c, a>>(b^c), a>>b^c,
		(a>>b)&^c, a>>(b&^c), a>>b&^c,
		(a>>b)<<c, a>>(b<<c), a>>b<<c,
		(a>>b)>>c, a>>(b>>c), a>>b>>c,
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
		a<<b == c, a == b<<c,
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
		a<<b != c, a != b<<c,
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
		a<<b < c, a < b<<c,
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
		a<<b <= c, a <= b<<c,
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
		a<<b > c, a > b<<c,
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
		a<<b >= c, a >= b<<c,
		p == (a >= b), (a >= b) != q, a >= b && p, p || a >= b, !(a >= b) || q && p,
	)
	fmt.Println("both",
		p && q || a < b, p && (q || a < b), (p || q) && a > b, p || q && a > b, (p == q) == (a == b), p == q == p,
		!p && !q, !(p && q), p && !(q || p),
	)
}

func casts(a int, b int32, c uint8, s string) {
	fmt.Println(int(b) < a, a < int(b), a+int(b) < a, a*int(c) < a+int(b), int(c)<<1 < a, int64(a) < int64(b)+1)
	fmt.Println(s[0] < 'z', 'a' < s[0], rune(s[0]) < 'z', 'a'+b < 'z', b+'a' < 'z', b-'a' > 'z', 'a' < b+1)
	fmt.Println(-a+int(b), -(a + int(b)), a - -a, a-(-a), ^a&int(c), ^(a & int(c)), 5-(3-a), 10-a-2)
}

func floats(x, y, z float64, s, t string) {
	fmt.Println((x+y)+z, x+(y+z), x+y+z, x-(y-z), x*y+z, x*(y+z), x/y*z, x/(y*z), x*y/z, x*(y/z))
	fmt.Println((s+t)+s, s+(t+s), s+t == t+s, s+t < t+s, len(s+t)+1, (s + t)[1], (s + t)[1:]+s)
}

func conditions(p point, list []int, n int) string {
	if (p == point{1, 2}) && n > 1 {
		return "both"
	}
	if n > 1 && (p == point{3, 4} || p == point{4, 3}) {
		return "either"
	}
	switch {
	case p == point{5, 6}, n == 7 && p.x > 0, n == 8:
		return "listed"
	case (n+1)*2 == 20:
		return "computed"
	case len(list) > 0 && list[0]*2+1 == n:
		return "indexed"
	case func() int { return n }()-1 == 40 || n < 0:
		return "called"
	}
	return "none"
}

func main() {
	for _, v := range [][3]int{{9, 7, 2}, {-100, 13, 3}, {4099, 11, 2}} {
		bits(v[0], v[1], v[2])
		compared(v[0], v[1], v[2], v[0] > 0, v[1] > 3)
	}
	named(250, 7, 3)
	named(1, 2, 5)
	casts(300, -7, 200, "hello")
	floats(0.1, 0.2, 0.3, "ab", "ba")
	fmt.Println(conditions(point{1, 2}, nil, 2), conditions(point{3, 4}, nil, 2), conditions(point{5, 6}, nil, 0),
		conditions(point{1, 0}, nil, 7), conditions(point{}, nil, 9), conditions(point{}, []int{3}, 7),
		conditions(point{}, nil, 41), conditions(point{}, nil, 4))
	sum, i := 1, 3
	sum += i*2 - (i - 1)
	sum <<= i - 1
	sum -= sum % (i + 2)
	sum &^= 1 | i
	fmt.Println(sum, -(-i), min(i+1, (sum-1)*2), [3]int{1, 2, 3}[i-(1+1)])
}
