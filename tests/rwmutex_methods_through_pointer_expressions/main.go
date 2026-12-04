package main

import (
	"fmt"
	"sync"
)

type Account struct {
	mu      sync.RWMutex
	Balance int64
}

func (a *Account) Deposit(n int64) {
	a.mu.Lock()
	defer a.mu.Unlock()
	a.Balance += n
}

func (a *Account) Snapshot() int64 {
	a.mu.RLock()
	defer a.mu.RUnlock()
	return a.Balance
}

type Bank struct {
	accounts map[int]*Account
}

func (b *Bank) Transfer(from, to int, n int64) {
	src, dst := b.accounts[from], b.accounts[to]
	src.Deposit(-n)
	dst.Deposit(n)
}

func (b *Bank) find(id int) *Account { return b.accounts[id] }

func main() {
	bank := &Bank{accounts: map[int]*Account{}}
	for i := 1; i <= 3; i++ {
		bank.accounts[i] = &Account{Balance: 100}
	}
	var wg sync.WaitGroup
	for i := 0; i < 30; i++ {
		wg.Add(1)
		go func(i int) {
			defer wg.Done()
			bank.Transfer(i%3+1, (i+1)%3+1, int64(i))
		}(i)
	}
	wg.Wait()
	var total int64
	for id := 1; id <= 3; id++ {
		total += bank.accounts[id].Snapshot()
	}
	fmt.Println(total)
	list := []*Account{bank.find(1), bank.find(2)}
	done := make(chan int64)
	for i := range list {
		go func() { done <- list[i].Snapshot() + bank.find(3).Snapshot() }()
	}
	fmt.Println(<-done+<-done == total+bank.accounts[3].Snapshot())
}
