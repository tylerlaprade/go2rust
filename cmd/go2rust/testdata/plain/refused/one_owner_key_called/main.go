package main

import "fmt"

func next() string {
	fmt.Println("key")
	return "k"
}

func main() {
	m := map[string]int{}
	m[next()] += 1
	fmt.Println(m["k"])
}
