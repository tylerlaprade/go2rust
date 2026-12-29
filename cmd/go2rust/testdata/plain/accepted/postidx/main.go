package main

import "fmt"

func main() {
	a := [4]int{1, 2, 3, 4}
	j := 0
	j, a[j+1] = 2, 9
	fmt.Println(j, a[0], a[1], a[2], a[3])
	a[j], a[j+1] = a[j+1], a[j]
	fmt.Println(a[2], a[3])
}
