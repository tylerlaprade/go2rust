// A loop that locks the mutex of each value a map or a slice points to
// takes the mutex out of the value's cell first, so it does not wait on a
// goroutine that holds the mutex while it reads the value.
package main

import (
	"fmt"
	"sort"
	"sync"
)

type Account struct {
	mu      sync.Mutex
	rw      sync.RWMutex
	balance int64
	reads   int
}

type Bank struct {
	mu       sync.RWMutex
	accounts map[int]*Account
	list     []*Account
}

func (b *Bank) Total() int64 {
	b.mu.RLock()
	defer b.mu.RUnlock()
	var t int64
	for _, a := range b.accounts {
		a.mu.Lock()
		t += a.balance
		a.mu.Unlock()
	}
	return t
}

func (b *Bank) Reads() int {
	n := 0
	for i := range b.list {
		b.list[i].rw.RLock()
		n += b.list[i].reads
		b.list[i].rw.RUnlock()
	}
	return n
}

func (b *Bank) Get(id int) *Account {
	b.mu.RLock()
	defer b.mu.RUnlock()
	return b.accounts[id]
}

func main() {
	a1, a2 := &Account{balance: 5}, &Account{balance: 7}
	bank := &Bank{accounts: map[int]*Account{1: a1, 2: a2}, list: []*Account{a1, a2}}
	var wg sync.WaitGroup
	for i := 0; i < 20; i++ {
		wg.Add(1)
		go func(i int) {
			defer wg.Done()
			a := bank.Get(1 + i%2)
			a.mu.Lock()
			a.balance++
			a.mu.Unlock()
			a.rw.Lock()
			a.reads++
			a.rw.Unlock()
			_ = bank.Total()
			_ = bank.Reads()
		}(i)
	}
	wg.Wait()
	ids := []int{}
	for id := range bank.accounts {
		ids = append(ids, id)
	}
	sort.Ints(ids)
	fmt.Println(bank.Total(), bank.Reads(), ids)
}
