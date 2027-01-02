//go:build go1.22

package main

import "fmt"

func newer() {
	var read []func() int
	for i := 0; i < 3; i++ {
		read = append(read, func() int { return i })
	}
	for _, v := range []int{4, 5} {
		read = append(read, func() int { return v })
	}
	for i := range 3 {
		read = append(read, func() int { return i })
	}
	show("a newer file", read)
	at := generic([]int{1, 2})
	fmt.Println(at[0] == at[1], *at[0])
}
