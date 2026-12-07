// Goroutines that delete map entries by integer variables under a mutex:
// a local, a loop's variable and a struct's field.
package main

import (
	"fmt"
	"sync"
)

type Seat int

type Theater struct {
	mu   sync.Mutex
	free map[Seat]bool
	next Seat
}

func (t *Theater) Book() Seat {
	t.mu.Lock()
	defer t.mu.Unlock()
	seat := t.next
	delete(t.free, seat)
	t.next++
	return seat
}

func (t *Theater) Release(s Seat) {
	t.mu.Lock()
	defer t.mu.Unlock()
	t.free[s] = true
}

func main() {
	t := &Theater{free: map[Seat]bool{}, next: 1}
	for s := Seat(1); s <= 6; s++ {
		t.free[s] = true
	}
	var wg sync.WaitGroup
	booked := make(chan int, 4)
	for i := 0; i < 4; i++ {
		wg.Add(1)
		go func() {
			defer wg.Done()
			booked <- int(t.Book())
		}()
	}
	wg.Wait()
	close(booked)
	total := 0
	for s := range booked {
		total += s
	}
	fmt.Println(total, len(t.free))

	var mu sync.Mutex
	scores := map[int]int{10: 1, 20: 2, 30: 3, 40: 4}
	for i := 1; i <= 2; i++ {
		wg.Add(1)
		go func() {
			defer wg.Done()
			key := i * 20
			mu.Lock()
			delete(scores, key)
			mu.Unlock()
		}()
	}
	wg.Wait()
	fmt.Println(scores)
	t.Release(2)
	fmt.Println(len(t.free), t.free[2], t.free[5])
}
