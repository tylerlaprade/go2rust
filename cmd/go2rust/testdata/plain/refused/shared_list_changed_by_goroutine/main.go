package main

import "fmt"

func show(list []int, start, done chan bool) {
	start <- true
	<-done
	fmt.Println(list[0], len(list))
}

func main() {
	list := []int{1, 2, 3}
	part := list[:2]
	start, done := make(chan bool), make(chan bool)
	go func() {
		<-start
		part[0] = 9
		done <- true
	}()
	show(list, start, done)
	fmt.Println(list[0], part[0])
}
