package main

import "fmt"

const dot = '.'

func value(b byte) int {
	if b >= '0' && b <= '9' {
		return int(b - '0')
	}
	switch b {
	case '\'', '\\', '"':
		return -1
	case '\n', '\x00', '\xff':
		return -2
	}
	return int(b) - 'a'
}

func counts(s string) (int, int, int) {
	points, wide, dots := 0, 0, 0
	for i, r := range s {
		if r == '.' || '…' == r {
			points += i
		}
		if r > '\u007f' && !(r <= 'é') {
			wide++
		}
	}
	for _, r := range s {
		if r == dot {
			dots++
		}
	}
	return points, wide, dots
}

func kinds(s string) int {
	total := 0
	for _, r := range s {
		switch r {
		case 'a', 'e':
			total++
		case '\'', '\u202e':
			total += 10
		default:
			total += 100
		}
		switch r {
		case ('z'):
			total += 1000
		}
	}
	return total
}

func shift(s string) int {
	total := 0
	for _, r := range s {
		if r >= 'a' && r <= 'z' {
			total = total*2 + int(r-'a')
		}
	}
	return total
}

func scan(list []byte) int {
	depth := 0
	for i := 0; i < len(list); i++ {
		if list[i] == '(' {
			depth++
		} else if list[i] == ')' {
			depth--
		}
	}
	return depth
}

func main() {
	for _, b := range []byte{'0', '7', '\'', '\\', '"', '\n', 0, 255, 'c', 'A'} {
		fmt.Println(value(b))
	}
	points, wide, dots := counts("a.b…é世.")
	fmt.Println(points, wide, dots)
	fmt.Println(kinds("ae'z\u202e"), shift("Go rust"), scan([]byte{'(', '(', 'a', ')'}))
	first, sum := 'x', 'a'+1
	sum += 'b'
	fmt.Println(first, sum, 'c', int('d')*2, uint16('e')<<1)
	if first < 'y' {
		fmt.Println("less")
	}
}
