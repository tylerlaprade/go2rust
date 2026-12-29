package main

import "fmt"

const (
	greeting = "ok"
	copied   = greeting
	percent  = "%%"
	spaces   = "  \n"
	nothing  = ""
)

func main() {
	fmt.Printf(greeting)
	fmt.Printf(copied)
	fmt.Printf(elsewhere)
	fmt.Printf(percent)
	fmt.Printf(spaces)
	fmt.Printf(nothing)
	fmt.Println(fmt.Sprintf(greeting))
}
