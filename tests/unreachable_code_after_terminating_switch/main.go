// Code after a switch, a type switch or a select whose every case returns,
// as panic("unreachable") is, can't run and still builds.
package main

import "fmt"

func kind(x any) string {
	switch v := x.(type) {
	case int:
		return fmt.Sprint("int ", v)
	case string:
		return "string " + v
	default:
		return "other"
	}
	panic("not reached")
}

func sign(n int) int {
	switch {
	case n > 0:
		return 1
	case n < 0:
		return -1
	default:
		return 0
	}
	panic("unreachable")
}

func grade(n int) string {
	switch n / 10 {
	case 10, 9:
		return "A"
	case 8:
		return "B"
	default:
		return "C"
	}
}

func first(a, b chan int) int {
	select {
	case v := <-a:
		return v
	case v := <-b:
		return v * 10
	}
	panic("unreachable")
}

func main() {
	fmt.Println(kind(3), kind("s"), kind(2.5), sign(-4), sign(0), grade(95), grade(70))
	a := make(chan int, 1)
	a <- 7
	fmt.Println(first(a, make(chan int)))
}
