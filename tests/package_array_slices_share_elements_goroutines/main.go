package main

import "fmt"

// A slice of a package-level array shares the array's elements, as a slice
// of a local array does.
var table = [4]int{1, 2, 3, 4}
var tail = table[1:]

var lookup [257]int
var shifted = lookup[1:]

func init() {
	for i := range lookup {
		lookup[i] = i - 1
	}
}

// The same program with a goroutine, so every value is behind a lock.
func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done

	table[1] = 20
	tail[2] = 40
	fmt.Println(table, tail, len(tail), cap(tail))

	whole := table[:]
	whole[0] = 10
	fmt.Println(table[0], whole)

	var minusOne int8 = -1
	y := int(uint8(minusOne))
	fmt.Println(shifted[y], shifted[0])

	var buf [8]byte
	n := copy(buf[:], "hello")
	s := buf[2:4]
	s[0] = 'X'
	fmt.Println(n, string(buf[:n]))
}
