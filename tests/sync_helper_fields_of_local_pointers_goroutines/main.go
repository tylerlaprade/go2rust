// Accounts with their own mutexes in a ledger whose sync.Cond and
// sync.RWMutex are fields reached through local pointers, used by many
// goroutines: transfers lock in a fixed order, and main waits on the
// ledger's cond until every worker reports.
package main

import (
	"errors"
	"fmt"
	"sync"
)

type Account struct {
	mu      sync.Mutex
	id      int
	balance int
	moves   int
}

var ErrFunds = errors.New("insufficient funds")

func transfer(from, to *Account, amt int) error {
	first, second := from, to
	if to.id < from.id {
		first, second = to, from
	}
	first.mu.Lock()
	defer first.mu.Unlock()
	second.mu.Lock()
	defer second.mu.Unlock()
	if from.balance < amt {
		return fmt.Errorf("transfer %d from %d: %w", amt, from.id, ErrFunds)
	}
	from.balance -= amt
	to.balance += amt
	from.moves++
	to.moves++
	return nil
}

type Ledger struct {
	mu    sync.RWMutex
	accts map[int]*Account
	cond  *sync.Cond
	done  int
}

func (l *Ledger) Get(id int) *Account {
	l.mu.RLock()
	defer l.mu.RUnlock()
	return l.accts[id]
}

func main() {
	l := &Ledger{accts: map[int]*Account{}}
	l.cond = sync.NewCond(&l.mu)
	for i := 1; i <= 4; i++ {
		l.accts[i] = &Account{id: i, balance: 100}
	}
	var failMu sync.Mutex
	fails := 0
	for w := 0; w < 8; w++ {
		go func(w int) {
			for k := 0; k < 25; k++ {
				from := l.Get(1 + (w+k)%4)
				to := l.Get(1 + (w+k+1)%4)
				if err := transfer(from, to, 7+w); errors.Is(err, ErrFunds) {
					failMu.Lock()
					fails++
					failMu.Unlock()
				}
			}
			l.mu.Lock()
			l.done++
			l.cond.Broadcast()
			l.mu.Unlock()
		}(w)
	}
	l.mu.Lock()
	for l.done < 8 {
		l.cond.Wait()
	}
	l.mu.Unlock()
	total, moves := 0, 0
	for _, a := range l.accts {
		total += a.balance
		moves += a.moves
	}
	fmt.Println(total, moves+2*fails == 400)
}
