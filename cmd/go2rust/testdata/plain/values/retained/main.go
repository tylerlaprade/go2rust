package main

import "fmt"

func main() {
	a := []int{1, 2, 3}
	p := &a[0]
	*p += 7
	fmt.Println(a[0])
}
