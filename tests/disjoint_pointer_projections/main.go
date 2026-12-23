package main

import "fmt"

type pair struct {
	a, b int
}

type container struct {
	list []int
	arr  [4]int
}

func report(action func()) {
	defer func() { fmt.Println(recover()) }()
	action()
}

func main() {
	p := &pair{a: 3}
	array := &[2]int{7, 0}
	total := make(chan int)
	done := make(chan bool)
	go func() {
		sum := 0
		for i := 0; i < 100; i++ {
			sum += p.a + array[0]
		}
		total <- sum
	}()
	go func() {
		for i := 0; i < 100; i++ {
			p.b = i
			array[1] = i + 1
		}
		done <- true
	}()
	sum := <-total
	<-done
	fmt.Println(sum, p.b, array[1])

	var none *container
	i := 9
	report(func() { fmt.Println(none.list[i]) })
	report(func() { fmt.Println(none.arr[0]) })
}
