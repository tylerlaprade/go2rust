package main

import "fmt"

func main() {
	for _, room := range []int{2, 3, 4, 7, 8, 16, 31, 64, 129, 255, 256, 257, 513, 526, 537, 538, 1024, 2032, 3277, 4096, 8192} {
		a := make([]int, 1, room)
		for len(a) < room {
			a = append(a, len(a))
		}
		p := &a[0]
		a = append(a, 1)
		fmt.Println(room, cap(a), a[room-1], p == &a[0])
	}
}
