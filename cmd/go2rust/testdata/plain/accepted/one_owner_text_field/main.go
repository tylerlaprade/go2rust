package main

import "fmt"

func main() {

	s := []T{{"first"}, {"second"}}
	s[0].X = s[1].X
	fmt.Println(s[0].X, s[1].X)
}

type T struct{ X string }
