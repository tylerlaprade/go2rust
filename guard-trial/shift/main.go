package main

import (
	"errors"
	"fmt"
	"iter"
	"os"
	"runtime"
	"strconv"
	"sync"
	"sync/atomic"
	"time"
)

type tree struct {
	left, right *tree
	v           int
}

func grow(depth, v int) *tree {
	if depth == 0 {
		return &tree{v: v}
	}
	return &tree{grow(depth-1, v), grow(depth-1, v), v}
}

func (t *tree) sum() int {
	if t == nil {
		return 0
	}
	return t.v + t.left.sum() + t.right.sum()
}

type mover struct {
	ping, pong chan int
	n          int
	mu         sync.Mutex
	cond       *sync.Cond
}

func (m *mover) move() {
	m.n++
	switch m.n % 6 {
	case 0:
		runtime.Gosched()
	case 1:
		m.ping <- m.n
		if <-m.pong != m.n {
			panic("wrong reply")
		}
	case 2:
		time.Sleep(time.Microsecond)
	case 3:
		t := time.NewTimer(time.Microsecond)
		select {
		case <-t.C:
		case <-m.pong:
			panic("unexpected reply")
		}
	case 4:
		done := false
		go func() { m.mu.Lock(); done = true; m.mu.Unlock(); m.cond.Signal() }()
		m.mu.Lock()
		for !done {
			m.cond.Wait()
		}
		m.mu.Unlock()
	case 5:
		if grow(4, 1).sum() != 31 {
			panic("wrong sum")
		}
		runtime.Gosched()
	}
}

func (m *mover) recovers(i int) (got int) {
	defer func() { m.move(); got = recover().(int); m.move() }()
	defer m.move()
	m.move()
	panic(i)
}

func (m *mover) replaces(i int) (got error) {
	defer func() { got = recover().(error); m.move() }()
	defer func() { m.move(); panic(fmt.Errorf("%d: %w", i, recover().(error))) }()
	panic(errors.New("first"))
}

func (m *mover) runtimeError(i int) (got string) {
	defer func() { m.move(); got = recover().(error).Error(); m.move() }()
	var s []int
	m.move()
	return strconv.Itoa(s[i])
}

func (m *mover) exits() bool {
	done := make(chan bool, 1)
	go func() {
		defer func() { done <- recover() == nil }()
		defer runtime.Gosched()
		runtime.Goexit()
	}()
	return <-done
}

func (m *mover) pulls(i int) (sum int) {
	next, stop := iter.Pull(func(yield func(int) bool) {
		defer m.move()
		for k := range 3 {
			m.move()
			func() {
				defer func() { recover(); m.move() }()
				panic(k)
			}()
			if !yield(i + k) {
				return
			}
			m.move()
		}
	})
	defer stop()
	for range 2 {
		m.move()
		v, _ := next()
		sum += v
	}
	return sum
}

func (m *mover) pullPanics(i int) (got int) {
	defer func() { m.move(); got = recover().(int) }()
	next, stop := iter.Pull(func(yield func(int) bool) { m.move(); yield(1); m.move(); panic(i) })
	defer stop()
	next()
	m.move()
	next()
	return -1
}

func (m *mover) labels(i int) int {
	kept := map[int]string{}
	for k := range 5 {
		kept[i+k] = strconv.Itoa(i + k)
		m.move()
	}
	n := 0
	for k, v := range kept {
		m.move()
		if strconv.Itoa(k) == v {
			n++
		}
	}
	return n
}

func main() {
	n, _ := strconv.Atoi(os.Args[1])
	var stop atomic.Bool
	go func() {
		for !stop.Load() {
			runtime.GC()
			time.Sleep(200 * time.Microsecond)
		}
	}()
	var group sync.WaitGroup
	var wrong [8]atomic.Int64
	check := func(which int, ok bool) {
		if !ok {
			wrong[which].Add(1)
		}
	}
	for g := range 24 {
		group.Go(func() {
			m := &mover{ping: make(chan int), pong: make(chan int), n: g}
			m.cond = sync.NewCond(&m.mu)
			go func() {
				for v := range m.ping {
					m.pong <- v
				}
			}()
			defer close(m.ping)
			for i := range n {
				v := g*n + i
				check(0, m.recovers(v) == v)
				check(1, m.replaces(v).Error() == fmt.Sprintf("%d: first", v))
				check(2, m.runtimeError(v) == fmt.Sprintf("runtime error: index out of range [%d] with length 0", v))
				check(3, m.exits())
				check(4, m.pulls(v) == 2*v+1)
				check(5, m.pullPanics(v) == v)
				check(6, m.labels(v) == 5)
				m.n++
			}
		})
	}
	group.Wait()
	stop.Store(true)
	for i := range wrong {
		fmt.Print(wrong[i].Load(), " ")
	}
	fmt.Println("done")
}
