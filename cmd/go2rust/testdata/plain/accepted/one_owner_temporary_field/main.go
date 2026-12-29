package main

import "fmt"

func main() {

	s := make([]T, 2)
	s[1].K = "z"
	s[0].K = s[1].K + "x"
	fmt.Println(s[0].K, s[1].K)
}

type T struct{ K string }
