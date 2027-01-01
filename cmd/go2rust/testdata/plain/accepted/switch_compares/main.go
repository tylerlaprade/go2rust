package main

import (
	"errors"
	"fmt"
)

func check(n int) error {
	if n > 1 {
		return errors.New("big")
	}
	return nil
}

func more(n int) int {
	fmt.Println("more", n)
	return n + 1
}

func main() {
	all := []string{"a", "b", "a!"}
	want := all[1]
	for _, x := range all {
		switch want {
		case x:
			fmt.Println("found", x)
		}
		switch x + "!" {
		case want, all[2]:
			fmt.Println("marked", x)
		default:
			fmt.Println("plain", x)
		}
	}
	for n := range 3 {
		err := check(n)
		switch err {
		case nil:
			fmt.Println("none")
		default:
			fmt.Println(err)
		}
		switch n {
		case more(0), more(1):
			fmt.Println("one or two", n)
		}
		switch len(all) - n {
		case more(1):
			fmt.Println("two left")
		}
	}
	n, m := 1, map[int]int{}
	for range 2 {
		switch n {
		case 1:
			fmt.Println("one")
			fallthrough
		case 2:
			m[n] += more(n)
		default:
			fmt.Println("never")
		}
		n++
	}
	fmt.Println(m[1], m[2])
	yes := true
	switch yes {
	case len(all) == 3:
		fmt.Println("three")
	}
}
