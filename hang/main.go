package main

import "time"

func spins(n int) int {
	for n != 1 {
		n = (n + 2) % 1000
	}
	return n
}

func main() {
	go func() {
		for {
			time.Sleep(time.Millisecond)
		}
	}()
	println(spins(0))
}
