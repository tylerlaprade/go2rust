package main

import (
	"fmt"
	"hash/crc32"
	"iter"
	"math/rand/v2"
	"runtime"
	"strings"
	"sync"
)

type world struct {
	r      *rand.Rand
	b      strings.Builder
	left   int
	stacks bool
	id     int
}

func (w *world) say(format string, args ...any) {
	fmt.Fprintf(&w.b, format, args...)
	if w.stacks {
		pcs := make([]uintptr, 400)
		frames := runtime.CallersFrames(pcs[:runtime.Callers(2, pcs)])
		for {
			f, more := frames.Next()
			switch name, ours := strings.CutPrefix(f.Function, "main."); {
			case ours:
				w.b.WriteString(" " + name)
			case f.Function == "runtime.gopanic" || f.Function == "runtime.Goexit":
				w.b.WriteString(" " + f.Function)
			}
			if !more {
				break
			}
		}
	}
	w.b.WriteByte('\n')
}

func (w *world) next() int { w.id++; return w.id }

func (w *world) step() {
	if w.left <= 0 {
		return
	}
	w.left--
	switch n := w.r.IntN(24); n {
	case 0, 1, 2:
		id := w.next()
		w.say("panic %d", id)
		panic(id)
	case 3:
		if w.r.IntN(3) == 0 {
			w.say("goexit")
			runtime.Goexit()
		}
		w.steps()
	case 4, 5, 6:
		w.recovers()
	case 7, 8:
		w.defers()
	case 9:
		w.named()
	case 10, 11:
		w.say("ranged %d", w.ranges())
	case 12:
		w.say("result %d", w.result())
	case 13:
		var once sync.Once
		once.Do(w.steps)
		once.Do(func() { w.say("never twice") })
	case 14:
		runtime.Gosched()
		w.steps()
	case 15:
		w.say("wrong depth %v", helper())
	case 16:
		w.direct()
	case 17:
		w.nilRead()
	case 18:
		w.method()
	case 19:
		w.returns()
	case 20:
		w.repanics()
	case 21:
		w.pulls()
	default:
		w.steps()
	}
}

func (w *world) steps() {
	for range 1 + w.r.IntN(3) {
		w.step()
	}
}

func helper() any { return recover() }

func (w *world) recovers() {
	id := w.next()
	defer func() {
		w.say("r%d in", id)
		if w.r.IntN(3) == 0 {
			w.step()
		}
		w.say("r%d got %v", id, recover())
		if w.r.IntN(2) == 0 {
			w.steps()
		}
		w.say("r%d out", id)
	}()
	w.steps()
}

func (w *world) defers() {
	id := w.next()
	for i := range 1 + w.r.IntN(4) {
		defer func() {
			w.say("d%d.%d", id, i)
			w.step()
		}()
		if w.r.IntN(3) == 0 {
			w.step()
		}
	}
	w.steps()
}

func (w *world) catch(id int, again bool) {
	w.say("c%d helper %v", id, helper())
	v := recover()
	w.say("c%d got %v", id, v)
	if again {
		w.say("c%d again %v", id, recover())
		w.step()
	}
}

func (w *world) named() {
	id := w.next()
	defer w.catch(id, w.r.IntN(2) == 0)
	defer w.say("n%d", id)
	w.steps()
}

func (w *world) direct() {
	defer w.steps()
	defer recover()
	w.steps()
}

func (w *world) nilRead() {
	defer func() { w.say("nil %v", recover()) }()
	var p *world
	w.id += p.left
}

type catcher interface{ stop(w *world) }
type value struct{ id int }
type outer struct{ value }

func (v value) stop(w *world) { w.say("m%d got %v", v.id, recover()) }

func (w *world) method() {
	var c catcher = value{w.next()}
	switch w.r.IntN(4) {
	case 0:
		defer c.stop(w)
	case 1:
		f := c.stop
		defer f(w)
	case 2:
		defer value.stop(value{w.next()}, w)
	case 3:
		defer outer{value{w.next()}}.stop(w)
	}
	w.steps()
}

func (w *world) result() (n int) {
	defer func() {
		if v, ok := recover().(int); ok {
			n += v * 100
		}
	}()
	n = w.next()
	w.steps()
	return n + 1
}

func (w *world) returns() {
	for i := range 3 {
		func() {
			defer func() { w.say("loop %d %v", i, recover()) }()
			if w.r.IntN(2) == 0 {
				return
			}
			w.steps()
		}()
	}
}

func (w *world) repanics() {
	defer func() {
		if v := recover(); v != nil {
			w.say("again %v", v)
			panic(v)
		}
	}()
	w.steps()
}

//go:noinline
func (w *world) ended(result *int) {
	*result++
	w.say("seq end %d", *result)
}

//go:noinline
func (w *world) seq(n int, result *int) iter.Seq[int] {
	return func(yield func(int) bool) {
		defer w.ended(result)
		if w.r.IntN(3) == 0 {
			defer w.step()
		}
		for i := range n {
			if !yield(i) {
				return
			}
		}
		w.step()
	}
}

func (w *world) ranges() (result int) {
	id := w.next()
	defer func() {
		if w.r.IntN(2) == 0 {
			w.say("range %d %v", id, recover())
		}
	}()
	for i := range w.seq(1+w.r.IntN(3), &result) {
		defer func() { w.say("body %d.%d", id, i); w.step() }()
		if w.r.IntN(4) == 0 {
			for j := range w.seq(2, &result) {
				defer w.say("inner %d.%d.%d", id, i, j)
				w.step()
				if w.r.IntN(4) == 0 {
					return 10 * w.next()
				}
			}
		}
		w.step()
		switch w.r.IntN(10) {
		case 0:
			return 100 * w.next()
		case 1:
			return
		case 2:
			result += 1000
		}
	}
	return result
}

func (w *world) pulls() {
	ended := 0
	next, stop := iter.Pull(w.seq(2, &ended))
	defer stop()
	for {
		v, ok := next()
		w.say("pull %d %v", v, ok)
		if !ok {
			return
		}
		w.step()
	}
}

func run(seed uint64, stacks bool) uint32 {
	w := &world{r: rand.New(rand.NewPCG(seed, 1)), left: 40, stacks: stacks}
	done := make(chan bool)
	go func() {
		defer close(done)
		defer func() { w.say("end %v", recover()) }()
		w.steps()
		w.steps()
	}()
	<-done
	return crc32.ChecksumIEEE([]byte(w.b.String()))
}

func main() {
	for seed := range uint64(400) {
		fmt.Printf("%d %08x\n", seed, run(seed, false))
		if seed%10 == 0 {
			fmt.Printf("%d with stacks %08x\n", seed, run(seed, true))
		}
	}
}
