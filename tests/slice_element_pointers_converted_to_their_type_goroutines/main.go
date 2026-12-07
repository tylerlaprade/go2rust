// A goroutine resets slice elements through pointers converted to their own
// pointer type.
package main

import "fmt"

type Slot struct{ N int }

func (s *Slot) Bump() { s.N += 10 }

func main() {
	done := make(chan []Slot)
	go func() {
		slots := make([]Slot, 3)
		for i := range slots {
			p := (*Slot)(&slots[i])
			p.Bump()
			p.N += i
		}
		done <- slots
	}()
	fmt.Println(<-done)
}
