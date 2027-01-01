package main

import (
	"fmt"
	"strconv"
)

func next(seed int) int {
	return (seed*1103515245 + 12345) % 2147483648
}

func made(seed int) string {
	pieces := []string{"0", "1", "2", "7", "8", "9", "12", "128", "32768", "2147483648", "+", "-", "_", " ", "x", ".", "٣", "0x"}
	text := ""
	for range seed/65536%5 + 1 {
		seed = next(seed)
		piece := seed / 65536 % 40
		if piece >= len(pieces) {
			piece %= 10
		}
		text += pieces[piece]
	}
	return text
}

func half(text string) int64 {
	n, err := strconv.ParseInt(text, 10, 64)
	if err != nil {
		return -7
	}
	return n / 2
}

func big(n int64) bool {
	fmt.Println("asked", n)
	return n > 100
}

func show(text string) {
	fmt.Println(text, half(text))
	if n, err := strconv.ParseInt(text, 10, 8); err == nil {
		fmt.Println("8", n)
	}
	if n, err := strconv.ParseInt(text, 10, 16); err == nil {
		fmt.Println("16", n)
	}
	if n, err := strconv.ParseInt(text, 10, 32); err == nil {
		fmt.Println("32", n)
	}
	if n, err := strconv.ParseInt(text, 10, 64); err == nil && n > 100 {
		fmt.Println("64", n)
	} else {
		fmt.Println("small or no number")
	}
	if n, err := strconv.ParseInt(text, 10, 0); err == nil && (n < 10 || n > 1000) && n != 7 {
		fmt.Println("int", n)
	}
	if n, err := strconv.ParseInt(text, 10, 64); err == nil && big(n) && n != 128 {
		fmt.Println("big", n)
	} else {
		fmt.Println("not big")
	}
	if _, err := strconv.ParseInt(text, 10, 64); err != nil {
		fmt.Println("no number")
	}
}

func main() {
	for _, text := range []string{"", "0", "-0", "+0", "+", "-", "+-1", "127", "128", "-128", "-129", "32767", "32768", "-32768", "-32769", "2147483647", "2147483648", "-2147483648", "-2147483649", "9223372036854775807", "9223372036854775808", "-9223372036854775808", "-9223372036854775809", "18446744073709551616", "9223372036854775808x", "007", "1_000", "0x10", "1e3", " 1", "1\n"} {
		show(text)
	}
	seed := 1
	for range 4000 {
		seed = next(seed)
		show(made(seed))
	}
}
