package main

import (
	"errors"
	"fmt"
	"os"
	"path/filepath"
	"runtime"
	"runtime/debug"
	"strings"
	"sync"
	"sync/atomic"
	"time"
)

const workers, rounds = 48, 60

type node struct {
	next  *node
	value int
	text  string
}

var failures atomic.Int64

func wrong(format string, args ...any) {
	if failures.Add(1) <= 20 {
		fmt.Printf("wrong: "+format+"\n", args...)
	}
}

func list(seed, n int) *node {
	var head *node
	for i := range n {
		head = &node{head, seed*1000 + i, fmt.Sprint(seed, "/", i)}
		if i%7 == 0 {
			runtime.Gosched()
		}
	}
	return head
}

func checkList(seed, n int, head *node) {
	for i := n - 1; i >= 0; i-- {
		if head == nil || head.value != seed*1000+i || head.text != fmt.Sprint(seed, "/", i) {
			wrong("list %d at %d", seed, i)
			return
		}
		head = head.next
	}
	if head != nil {
		wrong("list %d is too long", seed)
	}
}

func deep(n, seed int) int {
	var room [64]int
	for i := range room {
		room[i] = seed + n + i
	}
	if n%50 == 0 {
		runtime.Gosched()
	}
	below := 0
	if n > 0 {
		below = deep(n-1, seed)
	}
	for i := range room {
		if room[i] != seed+n+i {
			wrong("stack of %d at depth %d", seed, n)
			break
		}
	}
	return below + 1
}

func panics(seed int) (got string) {
	defer func() {
		runtime.Gosched()
		first := recover()
		got = fmt.Sprint(first)
	}()
	defer func() {
		defer func() {
			runtime.Gosched()
			if inner := recover(); fmt.Sprint(inner) != fmt.Sprint("inner ", seed) {
				wrong("inner panic of %d is %v", seed, inner)
			}
		}()
		runtime.Gosched()
		panic(fmt.Sprint("inner ", seed))
	}()
	runtime.Gosched()
	switch seed % 3 {
	case 0:
		var p *node
		return p.text
	case 1:
		s := make([]int, seed%5)
		return fmt.Sprint(s[seed%5+2])
	default:
		panic(fmt.Sprint("outer ", seed))
	}
}

func wantPanic(seed int) string {
	switch seed % 3 {
	case 0:
		return "runtime error: invalid memory address or nil pointer dereference"
	case 1:
		return fmt.Sprintf("runtime error: index out of range [%d] with length %d", seed%5+2, seed%5)
	default:
		return fmt.Sprint("outer ", seed)
	}
}

func goexits(seed int) {
	done := make(chan int, 2)
	go func() {
		defer func() { done <- seed }()
		defer runtime.Gosched()
		runtime.Goexit()
		done <- -1
	}()
	if got := <-done; got != seed {
		wrong("goexit of %d gave %d", seed, got)
	}
}

func files(dir string, seed int) {
	name := filepath.Join(dir, fmt.Sprint("f", seed))
	want := strings.Repeat(fmt.Sprint(seed, ","), 500)
	if err := os.WriteFile(name, []byte(want), 0o600); err != nil {
		wrong("write: %v", err)
		return
	}
	runtime.Gosched()
	got, err := os.ReadFile(name)
	if err != nil || string(got) != want {
		wrong("read of %d: %v", seed, err)
	}
	_, err = os.Stat(name + "-missing")
	runtime.Gosched()
	if !errors.Is(err, os.ErrNotExist) {
		wrong("stat of %d: %v", seed, err)
	}
	if err := os.Remove(name); err != nil {
		wrong("remove: %v", err)
	}
}

func ring(seed int) {
	const n = 12
	first := make(chan int)
	in := first
	for range n {
		from, out := in, make(chan int)
		go func() {
			for v := range from {
				out <- v + 1
			}
			close(out)
		}()
		in = out
	}
	go func() {
		for i := range 20 {
			first <- seed + i
		}
		close(first)
	}()
	i := 0
	for v := range in {
		if v != seed+i+n {
			wrong("ring of %d gave %d at %d", seed, v, i)
		}
		i++
	}
	if i != 20 {
		wrong("ring of %d ended after %d", seed, i)
	}
}

func locked(seed int) {
	done := make(chan struct{})
	go func() {
		defer close(done)
		runtime.LockOSThread()
		defer runtime.UnlockOSThread()
		for range 5 {
			runtime.Gosched()
			if got := panics(seed); got != wantPanic(seed) {
				wrong("locked panic of %d is %q", seed, got)
			}
		}
	}()
	<-done
}

func main() {
	dir, err := os.MkdirTemp("", "storm")
	if err != nil {
		panic(err)
	}
	defer os.RemoveAll(dir)
	stop := make(chan struct{})
	var helpers, all sync.WaitGroup
	helpers.Go(func() {
		for {
			select {
			case <-stop:
				return
			default:
				runtime.GC()
				time.Sleep(time.Millisecond)
			}
		}
	})
	var mutex sync.Mutex
	var shared sync.RWMutex
	cond := sync.NewCond(&mutex)
	pool := sync.Pool{New: func() any { return new([128]int) }}
	counts := map[int]int{}
	total, turn := 0, 0
	for w := range workers {
		all.Go(func() {
			for r := range rounds {
				seed := w*rounds + r
				kept := list(seed, 40)
				if got := panics(seed); got != wantPanic(seed) {
					wrong("panic of %d is %q", seed, got)
				}
				room := pool.Get().(*[128]int)
				for i := range room {
					room[i] = seed
				}
				runtime.Gosched()
				for i := range room {
					if room[i] != seed {
						wrong("pool of %d", seed)
						break
					}
				}
				pool.Put(room)
				mutex.Lock()
				total++
				runtime.Gosched()
				mutex.Unlock()
				shared.Lock()
				counts[seed%97]++
				shared.Unlock()
				shared.RLock()
				if counts[seed%97] < 1 {
					wrong("count of %d", seed)
				}
				shared.RUnlock()
				switch r % 6 {
				case 0:
					if got := deep(600, seed); got != 601 {
						wrong("depth of %d is %d", seed, got)
					}
				case 1:
					goexits(seed)
				case 2:
					files(dir, seed)
				case 3:
					ring(seed)
				case 4:
					locked(seed)
				case 5:
					select {
					case <-time.After(time.Duration(seed%3) * time.Millisecond):
					case <-stop:
						wrong("stopped early")
					}
					if stack := string(debug.Stack()); !strings.Contains(stack, "main.main") {
						wrong("stack of %d: %s", seed, stack)
					}
				}
				checkList(seed, 40, kept)
			}
			mutex.Lock()
			for turn != w {
				cond.Wait()
			}
			turn++
			cond.Broadcast()
			mutex.Unlock()
		})
	}
	all.Wait()
	close(stop)
	helpers.Wait()
	sum := 0
	for _, n := range counts {
		sum += n
	}
	fmt.Println(total, sum, turn, failures.Load())
}
