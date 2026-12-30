package main

import (
	"errors"
	"fmt"
)

func main() {
	a := []int{1}
	p := &a[0]
	err := errors.New("bad")
	if err != nil {
		*p++
		fmt.Println("failed", err, errors.Is(err, err))
	}
	if err != nil {
		err = nil
		fmt.Println(err)
	}
	fmt.Println(*p)
}
