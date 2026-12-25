package main

import (
	"errors"
	"fmt"
	"iter"
	"math"
	"os"
	"runtime"
	"sort"
	"strings"
	"sync"
	"syscall"
	"time"
)

type node struct {
	next *node
	v    int
	pad  [40]int
}

//go:noinline
func deref(n *node, i int) int { return n.next.pad[i%40] + n.v }

//go:noinline
func safe(n *node, i int) (r int) {
	defer func() {
		if e := recover(); e != nil {
			r = len(e.(runtime.Error).Error()) + i
		}
	}()
	return deref(n, i)
}

func nils(workers, each int) int {
	var wg sync.WaitGroup
	sums := make([]int, workers)
	for w := range workers {
		wg.Add(1)
		go func() {
			defer wg.Done()
			n := &node{v: w}
			for i := range each {
				sums[w] += safe(n, i)
				if i%64 == 0 {
					runtime.Gosched()
				}
			}
		}()
	}
	wg.Wait()
	t := 0
	for _, s := range sums {
		t += s
	}
	return t
}

//go:noinline
func clobber(a, b, c, d, e, f, g, h float64, k int) float64 {
	x := []float64{a, b, c, d, e, f, g, h}
	for i := range x {
		x[i] = math.Mod(math.Sqrt(math.Abs(x[i]*x[(i+1)%8]))+float64(a*b)-float64(c*d)+float64(e*f)-float64(g*h), 997)
	}
	if k%3 == 0 {
		panic(k)
	}
	return x[k%8]
}

//go:noinline
func guarded(a float64, k int) (r float64) {
	defer func() {
		if e := recover(); e != nil {
			r = float64(e.(int))
		}
	}()
	return clobber(a, a+1, a+2, a+3, a+4, a+5, a+6, a+7, k)
}

//go:noinline
func registers(n int) string {
	a, b, c, d := 1.5, 2.25, 3.125, 4.0625
	e, f, g, h := 5.5, 6.25, 7.125, 8.0625
	i, j, k, l, m := 1, 2, 3, 4, 5
	for q := range n {
		r := guarded(a, q)
		a, b, c, d = b+math.Mod(r, 7), c, d, a
		e, f, g, h = f, g, h, e+math.Mod(r, 3)
		i, j, k, l, m = j+q, k^q, l, m+int(r)%5, i
		a, h = math.Mod(a, 100), math.Mod(h, 100)
	}
	return fmt.Sprintf("%.6f %.6f %.6f %.6f %.6f %.6f %.6f %.6f %d %d %d %d %d", a, b, c, d, e, f, g, h, i, j, k, l, m)
}

//go:noinline
func grows(i int) (n int) {
	defer func() {
		recover()
		n = i
	}()
	b := make([]byte, 1<<16)
	m := map[int][]byte{i: b}
	s := strings.Repeat("x", 1<<14)
	f := func() int { return len(m[i]) + len(s) }
	parts := []string{s, s + s, fmt.Sprint(f())}
	sort.Slice(parts, func(a, b int) bool {
		if len(m) == 1 {
			panic(errors.New(parts[0][:4]))
		}
		return true
	})
	return f()
}

func maxrss() int64 {
	var u syscall.Rusage
	syscall.Getrusage(syscall.RUSAGE_SELF, &u)
	if runtime.GOOS == "darwin" {
		return u.Maxrss >> 20
	}
	return u.Maxrss >> 10
}

func pulls(n int) (out []string) {
	next, stop := iter.Pull(func(yield func(int) bool) {
		defer func() { out = append(out, fmt.Sprint("in sequence ", recover())) }()
		for i := range n {
			func() {
				defer func() {
					if e := recover(); e != nil {
						out = append(out, fmt.Sprint("step ", e))
					}
				}()
				if !yield(i) {
					panic("stopped")
				}
				if i%2 == 1 {
					panic(i)
				}
			}()
		}
		panic("end")
	})
	defer stop()
	for {
		v, ok := next()
		if !ok {
			return
		}
		out = append(out, fmt.Sprint(v))
	}
}

func pullPanics() (out string) {
	defer func() { out = fmt.Sprint(out, " caught ", recover()) }()
	next, _ := iter.Pull(func(yield func(int) bool) {
		yield(1)
		panic("through next")
	})
	next()
	next()
	return "none"
}

func exits() string {
	var log []string
	done := make(chan bool)
	go func() {
		defer close(done)
		defer func() { log = append(log, fmt.Sprint("outer ", recover())) }()
		func() {
			defer func() {
				defer func() { log = append(log, fmt.Sprint("inner ", recover())) }()
				panic("during exit")
			}()
			runtime.Goexit()
		}()
		log = append(log, "never")
	}()
	<-done
	return strings.Join(log, "; ")
}

func replaced() (s string) {
	defer func() { s += fmt.Sprint(" third ", recover()) }()
	defer func() {
		defer func() { s += fmt.Sprint(" second ", recover()) }()
		defer func() { panic("b") }()
		panic("c")
	}()
	panic("a")
}

func deep(n int, mu *sync.Mutex) int {
	if n == 0 {
		var m map[string]int
		m["x"] = 1
	}
	var keep [32]int
	keep[n%32] = n
	defer func() { keep[0]++ }()
	return deep(n-1, mu) + keep[n%32]
}

func catchDeep(n int) (s string) {
	var mu sync.Mutex
	mu.Lock()
	defer mu.Unlock()
	defer func() { s = fmt.Sprint(recover()) }()
	return fmt.Sprint(deep(n, &mu))
}

func moves() int {
	var wg sync.WaitGroup
	var mu sync.Mutex
	total := 0
	c := make(chan int)
	for w := range 32 {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for i := range 300 {
				got := func() (r int) {
					defer func() {
						runtime.Gosched()
						r = recover().(int)
						runtime.Gosched()
					}()
					select {
					case c <- w:
					case <-c:
					case <-time.After(20 * time.Microsecond):
					}
					runtime.Gosched()
					panic(w + i)
				}()
				mu.Lock()
				total += got
				mu.Unlock()
			}
		}()
	}
	wg.Wait()
	return total
}

func main() {
	fmt.Println("nils", nils(16, 20000))
	fmt.Println("registers", registers(20000))
	for i := range 2000 {
		grows(i)
	}
	before := maxrss()
	t := 0
	for i := range 20000 {
		t += grows(i)
	}
	after := maxrss()
	fmt.Println("grows", t, after < before*2+64)
	fmt.Fprintln(os.Stderr, "MB", before, after)
	fmt.Println(pulls(5))
	fmt.Println(pullPanics())
	fmt.Println(exits())
	fmt.Println(replaced())
	fmt.Println(catchDeep(5000))
	fmt.Println("moves", moves())
	runtime.GC()
	fmt.Println("nils again", nils(4, 5000))
}
