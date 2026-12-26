package main

import "math"

func main() {
	zero, big := 0.0, 1e308
	println("0/0", math.Float64bits(zero/zero))
	println("huge", math.Float64bits(big*10-big*10))
	println("huge times 0", math.Float64bits(big*10*zero))
	var small float32 = 1e38
	println("float32", math.Float32bits(small*10-small*10))
	println("signbit", math.Signbit(zero/zero))
}
