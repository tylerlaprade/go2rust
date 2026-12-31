package main

import (
	"fmt"
	"strconv"
)

func next(s string) int {
	n, err := strconv.Atoi(s)
	if err != nil {
		return -7
	}
	n++
	return n
}

func main() {
	for _, s := range []string{"", "0", "-0", "+0", "+", "-", "+-1", "-+1", "++1", " 1", "1 ", "1\n", "007", "1_000", "0x10", "1.0", "1e3", "٣", "9223372036854775807", "9223372036854775808", "-9223372036854775808", "-9223372036854775809", "+9223372036854775807", "00000000000000000000000000000012"} {
		if n, err := strconv.Atoi(s); err == nil {
			fmt.Println(n, next(s))
		} else {
			fmt.Println("not a number", next(s))
		}
	}
}
