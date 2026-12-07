// Goroutines that call methods returning several results read from the
// same struct under a mutex: each result is read before the next.
package main

import (
	"fmt"
	"sort"
	"sync"
)

type Account struct {
	mu      sync.Mutex
	balance int
	ops     int
	owner   string
}

func (a *Account) record() int {
	a.ops++
	return a.ops
}

func (a *Account) Deposit(n int) (int, int, string) {
	a.mu.Lock()
	defer a.mu.Unlock()
	a.balance += n
	return a.balance, a.record(), a.owner
}

type Point struct{ x, y int }

func (p *Point) XY() (int, int) { return p.x, p.y }

func main() {
	a := &Account{owner: "ann"}
	type result struct {
		balance, ops int
		owner        string
	}
	results := make(chan result, 4)
	var wg sync.WaitGroup
	for i := 1; i <= 4; i++ {
		wg.Add(1)
		go func() {
			defer wg.Done()
			b, ops, owner := a.Deposit(i * 10)
			results <- result{b, ops, owner}
		}()
	}
	wg.Wait()
	close(results)
	var all []result
	for r := range results {
		all = append(all, r)
	}
	sort.Slice(all, func(i, j int) bool { return all[i].ops < all[j].ops })
	last := all[len(all)-1]
	fmt.Println(len(all), last.balance, last.ops, last.owner)
	b, ops, owner := a.Deposit(0)
	fmt.Println(b, ops, owner)
	p := &Point{1, 2}
	done := make(chan bool)
	go func() {
		p.x, p.y = p.y, p.x+10
		done <- true
	}()
	<-done
	fmt.Println(p.XY())
}
