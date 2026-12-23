package main

import "fmt"

func pair(n int) (any, string) {
	if n > 0 {
		return n, "positive"
	}
	return "zero", "none"
}

func main() {
	for i := range 2 {
		switch u, _ := pair(i); v := u.(type) {
		case int:
			fmt.Println("int", v+1)
		case string:
			fmt.Println("string", v, u)
		}
		switch u, why := pair(i); u.(type) {
		case int:
			fmt.Println("int", why)
		default:
			fmt.Println("other", why)
		}
	}
}
