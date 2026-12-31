package main

import (
	"fmt"
)

func main() {
	name := "old"
	done := make(chan bool)
	go func(name string) {
		<-done
		fmt.Println(name)
		done <- true
	}(name)
	name = "new"
	done <- true
	<-done
	fmt.Println(name)
}
