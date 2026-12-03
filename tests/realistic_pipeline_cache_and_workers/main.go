// A concurrent program: a cache behind an RWMutex, sync.Once and atomic
// counters, a context-cancelled pipeline whose stages report errors on
// channels of error, a ticker loop, and a semaphore channel.
package main

import (
	"context"
	"errors"
	"fmt"
	"sort"
	"sync"
	"sync/atomic"
	"time"
)

type Cache struct {
	mu    sync.RWMutex
	data  map[int]string
	hits  atomic.Int64
	miss  atomic.Int64
	once  sync.Once
	ready chan struct{}
}

func (c *Cache) init() {
	c.once.Do(func() {
		c.data = make(map[int]string)
		c.ready = make(chan struct{})
		close(c.ready)
	})
}

func (c *Cache) Get(k int, compute func(int) string) string {
	c.init()
	<-c.ready
	c.mu.RLock()
	v, ok := c.data[k]
	c.mu.RUnlock()
	if ok {
		c.hits.Add(1)
		return v
	}
	c.miss.Add(1)
	v = compute(k)
	c.mu.Lock()
	if existing, ok := c.data[k]; ok {
		v = existing
	} else {
		c.data[k] = v
	}
	c.mu.Unlock()
	return v
}

func stage(ctx context.Context, in <-chan int, f func(int) (int, error)) (<-chan int, <-chan error) {
	out := make(chan int)
	errc := make(chan error, 1)
	go func() {
		defer close(out)
		defer close(errc)
		for v := range in {
			r, err := f(v)
			if err != nil {
				errc <- fmt.Errorf("stage on %d: %w", v, err)
				return
			}
			select {
			case out <- r:
			case <-ctx.Done():
				errc <- ctx.Err()
				return
			}
		}
	}()
	return out, errc
}

var errTooBig = errors.New("too big")

func main() {
	c := &Cache{}
	var wg sync.WaitGroup
	results := make([]string, 20)
	for i := 0; i < 20; i++ {
		wg.Add(1)
		go func() {
			defer wg.Done()
			results[i] = c.Get(i%5, func(k int) string { return fmt.Sprintf("v%d", k*k) })
		}()
	}
	wg.Wait()
	fmt.Println(results)
	fmt.Println(c.hits.Load()+c.miss.Load(), len(c.data), c.miss.Load() >= 5)

	ctx, cancel := context.WithCancel(context.Background())
	defer cancel()
	src := make(chan int)
	go func() {
		defer close(src)
		for i := 1; i <= 6; i++ {
			select {
			case src <- i:
			case <-ctx.Done():
				return
			}
		}
	}()
	doubled, e1 := stage(ctx, src, func(v int) (int, error) { return v * 2, nil })
	checked, e2 := stage(ctx, doubled, func(v int) (int, error) {
		if v > 8 {
			return 0, errTooBig
		}
		return v + 1, nil
	})
	var got []int
	for v := range checked {
		got = append(got, v)
	}
	cancel()
	var errs []string
	// The first stage may or may not see the cancel before its input
	// closes, so only whether it reported anything but that is checked.
	for err := range e1 {
		if !errors.Is(err, context.Canceled) {
			errs = append(errs, "unexpected: "+err.Error())
		}
	}
	for _, ec := range []<-chan error{e2} {
		for err := range ec {
			errs = append(errs, err.Error())
			if errors.Is(err, errTooBig) {
				errs = append(errs, "(too big)")
			}
		}
	}
	sort.Strings(errs)
	fmt.Println(got, errs)

	timeout := time.After(2 * time.Second)
	tick := time.NewTicker(10 * time.Millisecond)
	defer tick.Stop()
	ticks := 0
loop:
	for {
		select {
		case <-tick.C:
			ticks++
			if ticks == 3 {
				break loop
			}
		case <-timeout:
			fmt.Println("timeout")
			break loop
		}
	}
	fmt.Println("ticks", ticks)

	var counter int64
	var mu sync.Mutex
	total := 0
	var wg2 sync.WaitGroup
	for w := 0; w < 4; w++ {
		wg2.Add(1)
		go func(w int) {
			defer wg2.Done()
			for j := 0; j < 100; j++ {
				atomic.AddInt64(&counter, 1)
				mu.Lock()
				total += w
				mu.Unlock()
			}
		}(w)
	}
	wg2.Wait()
	fmt.Println(atomic.LoadInt64(&counter), total)

	sem := make(chan struct{}, 2)
	var active, maxActive int32
	var wg3 sync.WaitGroup
	for i := 0; i < 6; i++ {
		wg3.Add(1)
		go func() {
			defer wg3.Done()
			sem <- struct{}{}
			n := atomic.AddInt32(&active, 1)
			for {
				m := atomic.LoadInt32(&maxActive)
				if n <= m || atomic.CompareAndSwapInt32(&maxActive, m, n) {
					break
				}
			}
			time.Sleep(2 * time.Millisecond)
			atomic.AddInt32(&active, -1)
			<-sem
		}()
	}
	wg3.Wait()
	fmt.Println("max concurrent <= 2:", maxActive <= 2, active)
	select {
	case v, ok := <-make(chan int):
		fmt.Println("unexpected", v, ok)
	default:
		fmt.Println("default taken")
	}
}
