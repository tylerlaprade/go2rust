package main

import "fmt"

func ready(ok bool) string {
	if ok == true {
		return "yes"
	}
	if ok == false {
		return "no"
	}
	return "never"
}

func positive(n int) bool {
	if n > 0 {
		return true
	}
	return false
}

func negative(n int) bool {
	if n < 0 {
		return true
	} else {
		return false
	}
}

func same(n int) int {
	if n == 1 {
		return 5
	} else if n == 2 {
		return 5
	} else {
		return 6
	}
}

func stops(n int) {
	fmt.Println("stops", n)
	if n > 3 {
		return
	}
}

func nests(a, b bool) {
	if a {
		if b {
			fmt.Println("both")
		}
	}
	if a {
		fmt.Println("a")
	} else {
		if b {
			fmt.Println("b")
		}
	}
	if !a {
		fmt.Println("not a")
	} else {
		fmt.Println("a")
	}
	if a && !b || !a && b {
		fmt.Println("one")
	}
	if !(a && b) {
		fmt.Println("not both")
	}
	if a || a && b {
		fmt.Println("any")
	}
}

func empties(n int) {
	if n > 0 {
	}
	if n > 1 {
	} else {
		fmt.Println("else")
	}
	for i := 0; i < n; i++ {
	}
	{
	}
	switch {
	}
	switch n {
	case 1:
	case 2, 3:
		fmt.Println("few")
	default:
	}
}

func day(n int) string {
	switch n {
	case 0:
		return "Sunday"
	case 1:
		return "Monday"
	default:
		return "later"
	}
}

func grade(n int) string {
	switch {
	case n >= 90:
		return "A"
	case n >= 80:
		return "B"
	}
	return "C"
}

func main() {
	fmt.Println(ready(true), positive(1), negative(1), same(2))
	stops(1)
	stops(5)
	nests(true, false)
	nests(false, true)
	empties(2)
	fmt.Println(day(0), day(4), grade(85), grade(10))
	var done bool
	for !done {
		done = true
	}
	for i := 0; ; i++ {
		if i > 2 {
			break
		}
	}
	for {
		if done {
			fmt.Println("done")
			break
		}
	}
	for i := 0; i < 3; i++ {
		if i == 1 {
			continue
		}
		fmt.Println(i)
		continue
	}
	s := ""
	if s == "" {
		fmt.Println("empty")
	}
	if len(s) == 0 {
		fmt.Println("empty")
	}
	if len(s) > 0 || len(s) != 0 || len(s) >= 1 || 0 < len(s) || len(s) < 1 {
		fmt.Println("odd")
	}
	fmt.Println()
	fmt.Println("")
	fmt.Println("a", "b", 1, true, 'x')
	fmt.Printf("%s %d\n", "text", 4)
	fmt.Printf("line\n")
}
