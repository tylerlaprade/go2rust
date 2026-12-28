package main

import "fmt"

func main() {
	i := 100
	sum := 0
	for i := 1; i <= 10; i++ {
		sum += i
	}
	fmt.Println(i, sum)
}
