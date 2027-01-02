package main

import (
	"fmt"
	"math"
)

const big = math.MaxUint

func main() {
	x := 3
	var u uint8 = 1
	// An untyped constant count is a uint, however it is written.
	fmt.Println(x<<1.0, x<<(1+0i), x>>1.0, u<<2.0)
	fmt.Println(x<<(big+0), x>>(big+0.), x<<(big+0.+0i))
	x <<= 2.0
	u <<= (3 + 0i)
	fmt.Println(x, u)
	// A float constant converted to an integer type.
	const f = 4.0
	var n int64 = f
	fmt.Println(n<<1, int(f)<<f)
}
