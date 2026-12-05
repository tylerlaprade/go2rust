// A bank whose accounts each have a mutex: transfers on goroutines lock
// two accounts in id order, a total locks each account in a range over the
// map, and errors.Is tells insufficient funds from a missing account.
package main

import (
	"errors"
	"fmt"
	"sort"
	"sync"
)

type Account struct {
	mu      sync.Mutex
	ID      int
	Owner   string
	balance int64
	history []string
}

var ErrInsufficient = errors.New("insufficient funds")

type Bank struct {
	mu       sync.RWMutex
	accounts map[int]*Account
	nextID   int
}

func (b *Bank) Open(owner string, deposit int64) *Account {
	b.mu.Lock()
	defer b.mu.Unlock()
	b.nextID++
	a := &Account{ID: b.nextID, Owner: owner, balance: deposit}
	if b.accounts == nil {
		b.accounts = make(map[int]*Account)
	}
	b.accounts[a.ID] = a
	return a
}

func (b *Bank) Transfer(from, to int, amt int64) error {
	b.mu.RLock()
	src, dst := b.accounts[from], b.accounts[to]
	b.mu.RUnlock()
	if src == nil || dst == nil {
		return fmt.Errorf("transfer %d->%d: no such account", from, to)
	}
	first, second := src, dst
	if first.ID > second.ID {
		first, second = second, first
	}
	first.mu.Lock()
	defer first.mu.Unlock()
	second.mu.Lock()
	defer second.mu.Unlock()
	if src.balance < amt {
		return fmt.Errorf("transfer %d->%d of %d: %w", from, to, amt, ErrInsufficient)
	}
	src.balance -= amt
	dst.balance += amt
	src.history = append(src.history, fmt.Sprintf("-%d", amt))
	dst.history = append(dst.history, fmt.Sprintf("+%d", amt))
	return nil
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

func main() {
	bank := &Bank{}
	alice := bank.Open("alice", 1000)
	bob := bank.Open("bob", 500)
	carol := bank.Open("carol", 0)
	var wg sync.WaitGroup
	var mu sync.Mutex
	failures := map[string]int{}
	for i := 0; i < 50; i++ {
		wg.Add(1)
		go func(i int) {
			defer wg.Done()
			var err error
			switch i % 3 {
			case 0:
				err = bank.Transfer(alice.ID, bob.ID, 10)
			case 1:
				err = bank.Transfer(bob.ID, carol.ID, 5)
			default:
				err = bank.Transfer(carol.ID, alice.ID, 1000)
			}
			if err != nil {
				mu.Lock()
				if errors.Is(err, ErrInsufficient) {
					failures["insufficient"]++
				} else {
					failures["other"]++
				}
				mu.Unlock()
			}
		}(i)
	}
	wg.Wait()
	err := bank.Transfer(1, 99, 1)
	fmt.Println(bank.Total(), failures["insufficient"], failures["other"], err)
	fmt.Println(alice.balance, bob.balance, carol.balance)
	ids := make([]int, 0)
	for id := range bank.accounts {
		ids = append(ids, id)
	}
	sort.Ints(ids)
	for _, id := range ids {
		a := bank.accounts[id]
		fmt.Println(a.ID, a.Owner, len(a.history))
	}
}
