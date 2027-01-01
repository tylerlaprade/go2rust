package main

import (
	"fmt"
	"sync"
)

func main() {
	list, log, word := "", "", fmt.Sprintf("line%d", 1)
	var wg sync.WaitGroup
	wg.Add(2)
	go func() {
		defer wg.Done()
		for i := 0; i < 3; i++ {
			list = list + "item" + ","
		}
	}()
	go func() {
		defer wg.Done()
		for i := 0; i < 3; i++ {
			log += word + ";"
		}
	}()
	wg.Wait()
	fmt.Println(list, log)

	name := fmt.Sprintf("file%d", len(list))
	full := ""
	wg.Add(2)
	go func() {
		defer wg.Done()
		fmt.Println(name)
	}()
	go func() {
		defer wg.Done()
		copied := name + ".txt"
		full = copied + "!"
	}()
	wg.Wait()
	fmt.Println(full)
}
