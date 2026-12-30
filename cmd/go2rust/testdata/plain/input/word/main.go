package main

import "fmt"

func main() {
	for _, word := range []string{"first", "second"} {
		_, problem := fmt.Scanln(&word)
		if problem != nil {
			fmt.Println(problem)
		}
		fmt.Println(word)
	}
}
