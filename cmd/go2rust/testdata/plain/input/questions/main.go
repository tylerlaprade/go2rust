package main

import "fmt"

func Word() string {
	text := ""
	fmt.Print("word? ")
	_, problem := fmt.Scanln(&text)
	if problem != nil {
		fmt.Println(problem)
		return ""
	}
	return text
}

func Count() uint {
	var n uint
	fmt.Printf("count %d? ", n)
	_, problem := fmt.Scan(&n)
	if problem != nil {
		fmt.Println("failed")
	}
	return n
}

func main() {
	fmt.Println(Word(), Count())
	fmt.Scanln()
	fmt.Println(Word(), Count())
}
