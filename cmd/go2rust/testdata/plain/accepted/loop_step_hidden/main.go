package main

import "fmt"

func main() {
	total := 0
	for i := 0; i < 10; i += 3 {
		i := i * 2
		total += i
	}
	fmt.Println(total)
}
