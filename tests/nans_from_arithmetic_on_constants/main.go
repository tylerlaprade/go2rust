package main

import (
	"fmt"
	"math"
	"runtime"
)

func check(name string, got, onIntel, onArm uint64) {
	want := map[string]uint64{"amd64": onIntel, "arm64": onArm}[runtime.GOARCH]
	if got == want {
		fmt.Println(name, "has the processor's bits")
	} else {
		fmt.Printf("%s: %x, want %x\n", name, got, want)
	}
}

func main() {
	zero, large := 0.0, 1e308
	check("0/0", math.Float64bits(zero/zero), 0xfff8000000000000, 0x7ff8000000000000)
	check("infinity minus infinity", math.Float64bits(large*10-large*10), 0xfff8000000000000, 0x7ff8000000000000)
	check("infinity times 0", math.Float64bits(large*10*zero), 0xfff8000000000000, 0x7ff8000000000000)
	var narrow float32 = 1e38
	check("float32", uint64(math.Float32bits(narrow*10-narrow*10)), 0xffc00000, 0x7fc00000)
	fmt.Println("the sign bit is set on Intel only:", math.Signbit(zero/zero) == (runtime.GOARCH == "amd64"))
}
