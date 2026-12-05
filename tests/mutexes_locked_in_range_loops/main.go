// A range loop that locks the mutex of each account a map points to takes
// the mutex out of the account's cell first, so it does not wait on a
// goroutine that holds the mutex while it reads the account.
package main

import (
	"fmt"
	"sync"
)

type Account struct {
	mu      sync.Mutex
	balance int64
}

type Bank struct {
	mu       sync.RWMutex
	accounts map[int]*Account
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

func (b *Bank) Get(id int) *Account {
	b.mu.RLock()
	src := b.accounts[id]
	b.mu.RUnlock()
	return src
}

func main() {
	bank := &Bank{accounts: map[int]*Account{1: {balance: 5}, 2: {balance: 7}}}
	var wg sync.WaitGroup
	for i := 0; i < 10; i++ {
		wg.Add(1)
		go func() {
			defer wg.Done()
			a := bank.Get(1)
			a.mu.Lock()
			a.balance++
			a.mu.Unlock()
			_ = bank.Total()
		}()
	}
	wg.Wait()
	fmt.Println(bank.Total())
}
