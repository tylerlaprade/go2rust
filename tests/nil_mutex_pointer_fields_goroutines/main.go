package main

import (
	"fmt"
	"sync"
)

// A nil *sync.Mutex field is nil: two values holding one compare equal,
// and assigning nil makes it nil again, with goroutines sharing the
// mutex (#377).
type K struct {
	Name string
	Mu   *sync.Mutex
}

func isNil(mu *sync.Mutex) bool {
	return mu == nil
}

func withLock(k K, f func()) {
	if k.Mu == nil {
		fmt.Println("no lock for", k.Name)
		f()
		return
	}
	k.Mu.Lock()
	defer k.Mu.Unlock()
	fmt.Println("locked", k.Name)
	f()
}

func main() {
	fmt.Println(K{"y", nil} == K{"y", nil})
	var a, b K
	fmt.Println(a == b, a.Mu == nil, a.Mu != nil)
	c := K{Name: "z"}
	fmt.Println(c.Mu == nil, c == K{Name: "z"})

	mu := &sync.Mutex{}
	d := K{"w", mu}
	fmt.Println(d == K{"w", mu}, d == K{"w", nil}, d.Mu != nil)
	d.Mu = nil
	fmt.Println(d == K{"w", nil}, d.Mu == nil)

	var local *sync.Mutex
	fmt.Println(local == nil, isNil(local), isNil(mu))
	local = mu
	fmt.Println(local == nil, local == mu)
	local = nil
	fmt.Println(local == nil, isNil(local))

	count := 0
	withLock(K{"free", nil}, func() { count++ })
	withLock(K{"guarded", mu}, func() { count++ })
	fmt.Println("count", count)

	var wg sync.WaitGroup
	shared := K{"shared", mu}
	for i := 0; i < 4; i++ {
		wg.Add(1)
		go func() {
			defer wg.Done()
			shared.Mu.Lock()
			count++
			shared.Mu.Unlock()
		}()
	}
	wg.Wait()
	fmt.Println("count", count, shared.Mu == mu, shared.Mu != nil)
}
