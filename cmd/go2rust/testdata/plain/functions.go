package main

import "fmt"

// add adds.
func add(a, b int) int { return a + b } // beside

// big reports whether n is big.
func big(n int) bool {
	// Ten is big.
	if n >= 10 {
		return true
	} else if n == 7 {
		return n > 6 && n < 8 || false
	}
	return false
}

func show(n uint8, _ int, ok bool) {
	fmt.Println("n is", n, ok, !ok, -5, 'a', "a\tb\"\\ {} \x00\u202e é", 0x10, true)
	fmt.Println()
	fmt.Println("")
	fmt.Println("two\nlines", add(1, 2)*3, (4 + int(n)), int8(n), uint16(n)|1, 2+3)
}

func main() {
	total := 0
outer:
	for i := 0; i < 5; i++ {
		for j := 0; ; j++ {
			if j == 3 {
				continue outer
			}
			if i == 4 {
				break outer
			}
			total = add(total, i*j)
		}
	}
	for total < 100 {
		total += total
	}
	match := total
	big := big(match)
	show(200, match, big)
	fmt.Println(match, big, total&^3, ^total, -total)
	{
		total := 3
		fmt.Println(total)
	}
}
