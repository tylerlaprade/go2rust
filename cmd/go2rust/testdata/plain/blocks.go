package main

import "fmt"

func main() {
	for i := 0; i < 3; i++ {
		i := i * 2
		fmt.Println(i)
	}
	for i := 9; i > 7; i-- {
		fmt.Println("down", i)
	}
	i := 40
	if j := i + 1; j > 3 {
		fmt.Println(j)
	}
	var k, m int = 3, 4
	var big uint64 = 18446744
	fmt.Println(i, k, m, big)
}
