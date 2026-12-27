package main

import (
	"errors"
	"fmt"
	"runtime"
	"strings"
	"sync"
	"sync/atomic"
	"unsafe"
)

type tree struct {
	left, right *tree
	n           int
}

func grow(depth int) *tree {
	if depth == 0 {
		return nil
	}
	return &tree{grow(depth - 1), grow(depth - 1), depth}
}

func (t *tree) sum() int {
	if t == nil {
		return 0
	}
	return t.n + t.left.sum() + t.right.sum()
}

var seen atomic.Int64

func load(at uintptr) { seen.Store(int64(*(*int)(unsafe.Pointer(at)))) }

func loadFloats(at uintptr, a, b, c float64) {
	d := a*b + c
	seen.Store(int64(d + *(*float64)(unsafe.Pointer(at))*a))
}

func compare(at uintptr, text string) {
	if unsafe.String((*byte)(unsafe.Pointer(at)), len(text)) == text {
		seen.Add(1)
	}
}

func copyFrom(at uintptr) {
	to := make([]byte, 300)
	copy(to, unsafe.Slice((*byte)(unsafe.Pointer(at)), len(to)))
	seen.Store(int64(to[7]))
}

func once(do func(at uintptr)) (s string) {
	t := grow(5)
	words := strings.Repeat("held ", 3)
	defer func() {
		r := recover()
		_, ok := r.(runtime.Error)
		s = fmt.Sprint(words, t.sum(), " ", ok, " ", r)
	}()
	do(uintptr(8 * t.n))
	return "went on"
}

func nested(depth int) (s string) {
	t := grow(4)
	defer func() {
		if recover() == nil {
			s += "nothing"
			return
		}
		s += fmt.Sprint(depth, t.sum(), " ")
		if depth > 0 {
			s += nested(depth - 1)
		}
	}()
	defer func() {
		defer func() { s += fmt.Sprint(recover() != nil, " ") }()
		load(24)
	}()
	load(16)
	return
}

func replaced() (s string) {
	t := grow(4)
	defer func() { s = fmt.Sprint(s, recover(), " ", t.sum()) }()
	defer func() {
		defer func() { panic(fmt.Errorf("third after %v", recover())) }()
		s = fmt.Sprint(recover() != nil, " ")
		panic(errors.New("second"))
	}()
	load(32)
	return
}

func exits() (s string) {
	t := grow(4)
	done := make(chan bool)
	go func() {
		defer close(done)
		defer func() { s = fmt.Sprint(s, recover(), " ", t.sum()) }()
		defer func() {
			s = fmt.Sprint(recover() != nil, " ")
			defer func() { recover() }()
			defer runtime.Goexit()
			load(48)
		}()
		load(40)
	}()
	<-done
	return
}

var cases = []struct {
	name string
	run  func() string
}{
	{"load", func() string { return once(load) }},
	{"store", func() string { return once(func(at uintptr) { *(*[3]int)(unsafe.Pointer(at)) = [3]int{1, 2, 3} }) }},
	{"floats", func() string { return once(func(at uintptr) { loadFloats(at, 1.5, 2.5, 3.5) }) }},
	{"compare", func() string { return once(func(at uintptr) { compare(at, "a text of some length") }) }},
	{"copy", func() string { return once(copyFrom) }},
	{"nested", func() string { return nested(3) }},
	{"replaced", replaced},
	{"exits", exits},
}

func main() {
	var stop atomic.Bool
	var collecting, working sync.WaitGroup
	collecting.Go(func() {
		for !stop.Load() {
			runtime.GC()
		}
	})
	first := make([]string, len(cases))
	different := make([]atomic.Int64, len(cases))
	for i, c := range cases {
		first[i] = c.run()
	}
	for range 3 {
		working.Go(func() {
			for range 200 {
				for i, c := range cases {
					if c.run() != first[i] {
						different[i].Add(1)
					}
				}
			}
		})
	}
	working.Wait()
	stop.Store(true)
	collecting.Wait()
	for i, c := range cases {
		fmt.Printf("%s: %s (%d differed)\n", c.name, first[i], different[i].Load())
	}
}
