package main

import (
	"fmt"
	"sort"
	"sync"
)

// A pointer to a sync.WaitGroup, RWMutex, Once or Cond is the helper
// itself, as a *sync.Mutex is: nil until one is assigned, equal only to
// the same one, and shared by every copy. Each is used as a struct field,
// a function result, a map value, a slice element, a range value and a
// method value.

type Job struct {
	ID   int
	wg   *sync.WaitGroup
	once *sync.Once
	rw   *sync.RWMutex
	cond *sync.Cond
}

func (j Job) finish() {
	if j.wg != nil {
		j.wg.Done()
	}
}

type Cache struct {
	rw   *sync.RWMutex
	data map[string]int
}

func (c *Cache) Get(k string) (int, bool) {
	c.rw.RLock()
	defer c.rw.RUnlock()
	v, ok := c.data[k]
	return v, ok
}

func (c *Cache) Set(k string, v int) {
	c.rw.Lock()
	c.data[k] = v
	c.rw.Unlock()
}

// Per-key locks kept in a map, made on first use.
type KeyLocks struct {
	mu    sync.Mutex
	locks map[string]*sync.Mutex
}

func (k *KeyLocks) get(key string) *sync.Mutex {
	k.mu.Lock()
	defer k.mu.Unlock()
	l, ok := k.locks[key]
	if !ok {
		l = &sync.Mutex{}
		k.locks[key] = l
	}
	return l
}

type Counter struct {
	*sync.Mutex
	n int
}

func newGroup() *sync.WaitGroup {
	return new(sync.WaitGroup)
}

func runAll(wg *sync.WaitGroup, n int, f func(int)) {
	for i := 0; i < n; i++ {
		wg.Add(1)
		go func() {
			defer wg.Done()
			f(i)
		}()
	}
}

func main() {
	var j Job
	fmt.Println(j.wg == nil, j.once == nil, j.rw == nil, j.cond == nil)
	j.finish()

	wg := newGroup()
	j2 := Job{ID: 2, wg: wg}
	fmt.Println(j2.wg != nil, j2.wg == wg, j2 == Job{ID: 2, wg: wg}, j2 == Job{ID: 2})
	wg.Add(1)
	go j2.finish()
	wg.Wait()

	c := &Cache{rw: &sync.RWMutex{}, data: map[string]int{}}
	g := new(sync.WaitGroup)
	runAll(g, 5, func(i int) { c.Set(fmt.Sprint("k", i), i*i) })
	g.Wait()
	v, ok := c.Get("k3")
	fmt.Println(v, ok, len(c.data))

	once := new(sync.Once)
	count := 0
	var mu sync.Mutex
	h := newGroup()
	runAll(h, 4, func(int) {
		once.Do(func() {
			mu.Lock()
			count++
			mu.Unlock()
		})
	})
	h.Wait()
	fmt.Println("count", count)

	var p *sync.WaitGroup
	fmt.Println(p == nil)
	p = h
	fmt.Println(p == nil, p == h, p == g)
	p = nil
	fmt.Println(p == nil)

	var once2 *sync.Once
	fmt.Println(once2 == nil)
	once2 = once
	once2.Do(func() { fmt.Println("never") })
	fmt.Println(once2 == once)

	var rwp *sync.RWMutex
	fmt.Println(rwp == nil)
	rwp = c.rw
	rwp.RLock()
	fmt.Println(rwp == c.rw)
	rwp.RUnlock()

	cv := sync.NewCond(&mu)
	var cp *sync.Cond
	fmt.Println(cp == nil, cv != nil)
	cp = cv
	fmt.Println(cp == cv)

	kl := &KeyLocks{locks: map[string]*sync.Mutex{}}
	totals := map[string]int{}
	var tmu sync.Mutex
	var all sync.WaitGroup
	for i := 0; i < 6; i++ {
		key := []string{"a", "b"}[i%2]
		all.Add(1)
		go func() {
			defer all.Done()
			l := kl.get(key)
			l.Lock()
			tmu.Lock()
			totals[key] += i
			tmu.Unlock()
			l.Unlock()
		}()
	}
	all.Wait()
	fmt.Println(totals, len(kl.locks), kl.get("a") == kl.get("a"), kl.get("a") == kl.get("b"))

	stripes := make([]*sync.Mutex, 3)
	for i := range stripes {
		stripes[i] = new(sync.Mutex)
	}
	counts := make([]int, 3)
	done := new(sync.WaitGroup)
	for i := 0; i < 9; i++ {
		done.Add(1)
		go func() {
			defer done.Done()
			s := stripes[i%3]
			s.Lock()
			counts[i%3]++
			s.Unlock()
		}()
	}
	done.Wait()
	fmt.Println(counts, stripes[0] != stripes[1])

	ctr := Counter{Mutex: &sync.Mutex{}}
	inc := func() {
		ctr.Lock()
		ctr.n++
		ctr.Unlock()
	}
	var incs sync.WaitGroup
	for i := 0; i < 5; i++ {
		incs.Add(1)
		go func() {
			defer incs.Done()
			inc()
		}()
	}
	incs.Wait()
	fmt.Println(ctr.n)

	finish := done.Done
	done.Add(2)
	go finish()
	go finish()
	done.Wait()

	groups := []*sync.WaitGroup{new(sync.WaitGroup), new(sync.WaitGroup)}
	var order []int
	var omu sync.Mutex
	for i, grp := range groups {
		grp.Add(1)
		go func() {
			defer grp.Done()
			omu.Lock()
			order = append(order, i)
			omu.Unlock()
		}()
	}
	for _, grp := range groups {
		grp.Wait()
	}
	sort.Ints(order)
	fmt.Println(order)
}
