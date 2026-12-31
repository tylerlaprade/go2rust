package main

import "fmt"

const (
	add = iota
	remove
	move
)

const quit = "quit"

const limit = 3

func next(n int) int {
	fmt.Println("asked")
	return n + 1
}

func operation(code int) string {
	switch code {
	case add:
		return "add"
	case remove, move:
		return "change"
	default:
		return "unknown"
	}
}

func sign(n int) int {
	const lowest = -9
	switch n {
	case lowest:
		n *= 2
	case -1, 0, 2:
		return 0
	}
	return n
}

func letter(r rune, b byte) (string, bool) {
	kind := "other"
	switch r {
	case 'a', 'e', 'i':
		kind = "vowel"
	case '\'', '\\', '\n', 'é':
		kind = "special"
	}
	switch b {
	case '0':
		return kind, true
	case 'x', 0xff:
		return kind + "!", true
	}
	return kind, false
}

func command(line string) string {
	switch line {
	case "":
		line = "empty"
	case quit:
		line += " now"
	case "a\tb", "{x}":
		return "text " + line
	default:
		line = "?" + line
	}
	return line
}

func early(n int) string {
	switch n {
	default:
		return "many"
	case 1:
		return "one"
	case 2:
		return "two"
	}
}

func loops() int {
	total := 0
	for i := 0; i < 8; i++ {
		switch i {
		case 2:
			continue
		case 4:
			if total > 3 {
				break
			}
			total += 100
		case limit:
			switch total {
			case 1:
				total += 10
			case 2, 5:
				total += 20
			}
		default:
			total += i
		}
		total++
	}
	return total
}

func scoped(start int) int {
	if n := start * 2; n > 4 {
		return n
	}
	switch m := start + 1; m {
	case 1:
		return m * 10
	case 2:
		start = m * 20
	}
	if k := start; k > 5 {
		start = k - 1
	} else if j := k + 1; j > 1 {
		start = j
	}
	k := 1
	for n := 0; n < 2; n++ {
		start += n + k
	}
	return start
}

func main() {
	fmt.Println(operation(add), operation(2), operation(7))
	fmt.Println(sign(-9), sign(-1), sign(2), sign(5))
	for _, r := range "aé'z\\" {
		kind, known := letter(r, 'x')
		fmt.Println(kind, known)
	}
	digit, known := letter('q', '0')
	high, unknown := letter('q', 254)
	fmt.Println(digit, known, high, unknown)
	for _, line := range []string{"", quit, "{x}", "a\tb", "go"} {
		fmt.Println(command(line))
		switch line {
		case "go":
			fmt.Println("went")
		}
		switch line {
		case "go", quit:
			fmt.Println("done")
		case "":
			fmt.Println("nothing")
		}
	}
	fmt.Println(early(0), early(1), early(2), loops())
	fmt.Println(scoped(0), scoped(1), scoped(2), scoped(3))
	n := 0
	switch next(n) {
	case 1:
		n += 5
	case 6:
		n = 100
	}
	fmt.Println(n)
	words := []string{"b", "a"}
	switch words[0] + words[1] {
	case "ab":
		fmt.Println("sorted")
	case "ba":
		fmt.Println("reversed")
	}
}
