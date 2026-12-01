package main

import "fmt"

// Go puts &, &^, << and >> with *, and | and ^ with +; Rust puts them all
// below +. Each expression mixes the levels without parentheses, as Go
// groups them (#541).
func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done

	x := uint64(0xFFFFFFFFFFFFFFFF)
	fmt.Println(x&(0xFFFFFFFFC<<28) + 1<<30)

	a, b, c := 6, 3, 1
	fmt.Println(a&b+c, a|b+c, a^b+c, a&^b+c, a<<1+c, a>>1+c)
	fmt.Println(c+a&b, c+a|b, c+a^b, c+a<<1, a*b&c, a%4|b)
	fmt.Println(a&b == 2, a|b != 7, a^b < c, a+b<<1, a<<1|b)

	var m, u uint8 = 3, 9
	fmt.Println(m+1 < u, m+1 <= u, uint8(m)+2 > u, m<<1 < u)

	// Comparisons do not chain in Rust.
	fmt.Println(a < b == (c < a), a == b != (b == c))

	f := 2.5
	fmt.Println(f*2+1 < 7, -f+3 > 0)
}
