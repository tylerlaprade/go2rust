package main

import (
	"fmt"
	"iter"
	"os"
	"runtime"
	"strconv"
)

type run struct {
	seed  uint64
	log   []byte
	steps int
	inGo  int
}

func (r *run) next(n int) int {
	r.seed ^= r.seed << 13
	r.seed ^= r.seed >> 7
	r.seed ^= r.seed << 17
	return int(r.seed % uint64(n))
}

func (r *run) say(s string) {
	r.log = append(r.log, s...)
	r.log = append(r.log, ' ')
}

type node struct {
	next *node
	v    [3]int
}
type mine struct{ n int }

func (m mine) Error() string { return "mine" + strconv.Itoa(m.n) }

type catcher interface{ catch() }
type byValue struct {
	r    *run
	name string
}
type byPointer struct{ byValue }

func (c byValue) catch()      { c.r.caught(c.name, recover()) }
func (c *byPointer) catch()   { c.r.caught("p"+c.name, recover()) }
func (r *run) catch()         { r.caught("method", recover()) }
func named(r *run, at string) { r.caught(at, recover()) }
func generic[T any](r *run, v T) {
	r.caught(fmt.Sprint(v), recover())
}

func (r *run) caught(at string, v any) {
	switch v := v.(type) {
	case nil:
		r.say(at + ":nil")
	case error:
		r.say(at + ":" + v.Error())
	default:
		r.say(at + ":" + fmt.Sprint(v))
	}
}

func (r *run) bad() {
	switch r.next(9) {
	case 0:
		var p *node
		p.v[r.next(3)]++
	case 1:
		s := make([]int, r.next(4))
		s[r.next(4)+len(s)]++
	case 2:
		z := r.next(1)
		r.steps /= z
	case 3:
		var m map[string]int
		m["a"] = 1
	case 4:
		panic(mine{r.next(5)})
	case 5:
		panic("text" + strconv.Itoa(r.next(9)))
	case 6:
		var a any = r
		_ = a.(catcher2)
	case 7:
		var f func()
		f()
	case 8:
		if r.inGo > 0 {
			r.say("exit")
			runtime.Goexit()
		}
		panic(r.next(100))
	}
}

type catcher2 interface{ nothing() }

func (r *run) each(n int) iter.Seq[int] {
	return func(yield func(int) bool) {
		defer r.say("each")
		for i := range n {
			if !yield(i) {
				return
			}
		}
	}
}

func (r *run) step(d int) (res int) {
	r.steps++
	if d == 0 || r.steps > 4000 {
		if r.next(3) > 0 {
			r.bad()
		}
		return 1
	}
	kind := r.next(16)
	r.say(strconv.Itoa(kind))
	x := [6]int{r.next(9), r.next(9), r.next(9), r.next(9), r.next(9), r.next(9)}
	defer func() { r.steps += x[0] & x[5] }()
	switch kind {
	case 0:
		defer func() { r.caught("lit", recover()); res = x[1] }()
	case 1:
		defer named(r, "named")
	case 2:
		defer r.catch()
	case 3:
		f := func() { r.caught("value", recover()) }
		if r.next(2) == 0 {
			f = r.catch
		}
		defer f()
	case 4:
		cs := []catcher{byValue{r, "v"}, &byPointer{byValue{r, "q"}}, &byValue{r, "w"}, r}
		defer cs[r.next(4)].catch()
	case 5:
		defer generic(r, x[2])
	case 6:
		defer func() {
			v := recover()
			r.caught("again", v)
			if v != nil && r.next(2) == 0 {
				panic(v)
			}
		}()
	case 7:
		f := func() {
			v := recover()
			r.caught("more", v)
			if r.next(2) == 0 {
				r.step(d - 1)
			}
		}
		defer f()
	case 8:
		defer func() { r.step(d - 1) }()
	case 9:
		for i := range r.each(3) {
			defer r.say("body" + strconv.Itoa(i))
			f := func() { r.caught("ranged", recover()) }
			defer f()
			if r.next(3) == 0 {
				r.step(d - 1)
			}
		}
	case 10:
		for i := range r.each(2) {
			defer func() { r.caught("lit"+strconv.Itoa(i), recover()) }()
			res += r.step(d - 1)
			if r.next(4) == 0 {
				return res
			}
		}
	case 11:
		next, stop := iter.Pull(func(yield func(int) bool) {
			if r.next(2) == 0 {
				f := func() { r.caught("pulled", recover()) }
				defer f()
			}
			for i := range 3 {
				if !yield(i + r.step(d-1)) {
					return
				}
			}
		})
		defer stop()
		f := func() { r.caught("puller", recover()) }
		defer f()
		was := r.inGo
		r.inGo = 0
		defer func() { r.inGo = was }()
		for v, ok := next(); ok; v, ok = next() {
			res += v
			r.step(d - 2 + d%2)
		}
	case 12:
		done := make(chan int)
		r.inGo++
		go func() {
			defer close(done)
			defer func() { r.caught("goroutine", recover()) }()
			f := func() { r.caught("inner", recover()) }
			if r.next(2) == 0 {
				defer f()
			}
			r.step(d - 1)
		}()
		<-done
		r.inGo--
	case 13:
		defer r.say("plain")
		runtime.Gosched()
	case 14:
		defer func() {
			defer named(r, "under")
			r.step(d - 1)
		}()
		defer func() {
			f := func() { r.caught("under value", recover()) }
			defer f()
			r.step(d - 1)
		}()
	case 15:
		defer recover()
		defer func() { func() { r.caught("too deep", recover()) }() }()
	}
	for range r.next(3) + 1 {
		res += r.step(d - 1)
	}
	if d%2 == 1 && r.next(4) == 0 {
		r.bad()
	}
	if y := x; y != x {
		r.say("CHANGED")
	}
	return res + x[3]
}

func one(seed uint64) (r *run) {
	r = &run{seed: seed*0x9E3779B97F4A7C15 + 1}
	defer func() { r.caught("top", recover()) }()
	r.step(2 + r.next(7))
	return r
}

func main() {
	n := 20000
	if len(os.Args) > 1 {
		n, _ = strconv.Atoi(os.Args[1])
	}
	for s := range n {
		r := one(uint64(s))
		h := uint64(14695981039346656037)
		for _, c := range r.log {
			h = (h ^ uint64(c)) * 1099511628211
		}
		if len(os.Args) > 2 {
			fmt.Println(string(r.log))
		}
		fmt.Println(s, r.steps, len(r.log), h)
	}
	var m runtime.MemStats
	runtime.ReadMemStats(&m)
	fmt.Fprintln(os.Stderr, "MB", m.HeapSys>>20)
}
