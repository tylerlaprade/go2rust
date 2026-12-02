package main

import "fmt"

func doIt() int { return 7 }

func u_X() int { return 2 }

func readValue(n int) int { return n * 3 }

// The parameter count is the Rust name of Count, which calls itself.
func Count(count int) int {
	if count == 0 {
		return 0
	}
	return 1 + Count(count-1)
}

// A local Go spells as the function shadows it in Go too.
func hash(key int) int { return key * 7 }

func lookup(key int) int {
	hash := hash(key)
	return hash + 1
}

func main() {
	// Rust spells doIt as do_it, and a binding of that name would shadow it.
	do_it := 1
	fmt.Println(do_it, doIt())

	// __x takes a new name, which must not be the one u_X takes either.
	__x := 4
	fmt.Println(__x, u_X())

	read_value := func(n int) int { return n + 1 }
	fmt.Println(read_value(5), readValue(5))

	total := 0
	for do_it := 0; do_it < 3; do_it++ {
		total += do_it + doIt()
	}
	fmt.Println(total)
	fmt.Println(Count(4), lookup(2))
}
