// Large variables of zero value: a global, one new makes, and a local
// whose address is taken, in a goroutine, which Go puts on the heap.
package main

import "fmt"

var big [256 << 20]byte

type Table struct {
	rows [4 << 20]int64
}

func fill(p *[32 << 20]byte) int {
	p[len(p)-1] = 3
	return int(p[0]) + int(p[len(p)-1])
}

func main() {
	big[len(big)-1] = 1
	fmt.Println(len(big), big[0], big[len(big)-1])

	t := new(Table)
	t.rows[len(t.rows)-1] = 7
	fmt.Println(len(t.rows), t.rows[len(t.rows)-1])

	done := make(chan int)
	go func() {
		var buf [32 << 20]byte
		done <- fill(&buf)
	}()
	fmt.Println(<-done)
}
