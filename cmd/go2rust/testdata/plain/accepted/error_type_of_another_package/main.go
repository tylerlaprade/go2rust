package main

import (
	"fmt"

	"example.org/p_error_type_of_another_package/store"
)

func main() {
	for n := range 3 {
		one, err := store.Take(n)
		if err != nil {
			fmt.Println("no:", err)
			continue
		}
		fmt.Println(one)
	}
	if err := store.Check(""); err != nil {
		fmt.Println(err)
	}
	fmt.Println(store.Check("a") == nil)
}
