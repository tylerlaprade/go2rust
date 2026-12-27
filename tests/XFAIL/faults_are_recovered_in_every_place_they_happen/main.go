package main

import (
	"fmt"
	"maps"
	"os"
	"reflect"
	"runtime"
	"slices"
	"sort"
	"strings"
	"sync"
	"sync/atomic"
	"unsafe"
)

type point struct{ x, y, z, w, v int }

var kept atomic.Int64

//go:noinline
func load(at uintptr) int {
	n := *(*int)(unsafe.Pointer(at))
	kept.Store(int64(n))
	return n
}

//go:noinline
func store(at uintptr, n int) { *(*int)(unsafe.Pointer(at)) = n }

//go:noinline
func leaf(a, b, c, d, e, f, g, h, i, j int, at uintptr) int {
	return a*b + c*d + e*f + g*h + i*j + *(*int)(unsafe.Pointer(at))
}

//go:noinline
func floats(at uintptr, a, b, c, d float64) float64 {
	s := 0.0
	for i := range 4 {
		s += a*b + c*d*float64(i)
	}
	return s * *(*float64)(unsafe.Pointer(at))
}

//go:noinline
func wide(at uintptr, n int) int {
	var pad [3000]int
	pad[n] = n
	p := *(*[600]int)(unsafe.Pointer(at))
	return pad[n+1] + p[n]
}

//go:noinline
func pair(at uintptr) point { return *(*point)(unsafe.Pointer(at)) }

func handle(s *string) {
	r := recover()
	_, ok := r.(runtime.Error)
	*s += fmt.Sprint(" ", ok, " ", r)
}

type keeper struct {
	name string
	said []string
}

func (k *keeper) done(s *string) {
	if r := recover(); r != nil {
		k.said = append(k.said, k.name)
		*s += fmt.Sprint(" ", k.said, " ", r)
	}
}

type ender interface{ done(*string) }

func named(f func()) (s string) {
	words := strings.Repeat("held ", 2)
	defer handle(&s)
	s = words
	f()
	return s + "went on"
}

func method(f func()) (s string) {
	k := &keeper{name: strings.Repeat("k", 3)}
	defer k.done(&s)
	f()
	return "went on"
}

func throughInterface(f func()) (s string) {
	var e ender = &keeper{name: "e"}
	defer e.done(&s)
	f()
	return "went on"
}

func stored(f func()) (s string) {
	h := handle
	defer h(&s)
	f()
	return "went on"
}

func generic[T any](v T, f func()) (s string) {
	defer handle(&s)
	defer func() { s += fmt.Sprint(v) }()
	f()
	return "went on"
}

func literal(f func()) (s string) {
	defer func() { s += fmt.Sprint(" ", recover()) }()
	f()
	return "went on"
}

func layers(f func()) (s string) {
	defer handle(&s)
	defer func() { s += named(func() { store(40, 1) }) }()
	defer fmt.Sprint(f)
	f()
	return
}

func exits(f func()) (s string) {
	done := make(chan bool)
	go func() {
		defer close(done)
		defer func() { s += " ended" }()
		func() {
			defer handle(&s)
			f()
		}()
		runtime.Goexit()
	}()
	<-done
	return
}

func exitsInside(f func()) (s string) {
	done := make(chan bool)
	go func() {
		defer close(done)
		defer handle(&s)
		defer runtime.Goexit()
		f()
	}()
	<-done
	return
}

func again(f func()) (s string) {
	defer handle(&s)
	defer func() {
		handle(&s)
		load(72)
	}()
	f()
	return
}

var recoverers = []struct {
	name string
	with func(func()) string
}{
	{"named", named}, {"method", method}, {"interface", throughInterface}, {"stored", stored},
	{"generic", func(f func()) string { return generic(point{1, 2, 3, 4, 5}, f) }},
	{"literal", literal}, {"layers", layers}, {"exits", exits}, {"exits inside", exitsInside}, {"again", again},
}

func locked(at uintptr) {
	var mu sync.Mutex
	inner := func() {
		mu.Lock()
		defer mu.Unlock()
		kept.Store(int64(load(at)))
	}
	func() {
		defer func() {
			r := recover()
			mu.Lock()
			mu.Unlock()
			panic(r)
		}()
		inner()
	}()
}

type shy struct{ at uintptr }

func (s shy) String() string { return fmt.Sprint(load(s.at)) }

func (s shy) Look(n int) int { return n + load(s.at) }

var shared = func() map[int]string {
	m := map[int]string{}
	for i := range 40 {
		m[i] = strings.Repeat("v", i)
	}
	return m
}()

var once sync.Once

var faults = []struct {
	name string
	f    func()
}{
	{"none", func() {}},
	{"load", func() { kept.Store(int64(load(16))) }},
	{"store", func() { store(24, 3) }},
	{"leaf", func() { kept.Store(int64(leaf(1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 32))) }},
	{"floats", func() { kept.Store(int64(floats(48, 1.5, 2.5, 3.5, 4.5))) }},
	{"wide", func() { kept.Store(int64(wide(8, 50))) }},
	{"struct", func() { kept.Store(int64(pair(56).z)) }},
	{"copy", func() { copy(make([]byte, 500), unsafe.Slice((*byte)(unsafe.Pointer(uintptr(16))), 500)) }},
	{"copy to", func() { copy(unsafe.Slice((*byte)(unsafe.Pointer(uintptr(16))), 500), make([]byte, 500)) }},
	{"clear", func() { clear(unsafe.Slice((*int)(unsafe.Pointer(uintptr(16))), 90)) }},
	{"text", func() {
		if unsafe.String((*byte)(unsafe.Pointer(uintptr(64))), 30) == strings.Repeat("a", 30) {
			kept.Add(1)
		}
	}},
	{"map key", func() {
		kept.Store(int64(len(map[string]int{"a": 1, "b": 2}) + map[string]int{"a": 1}[unsafe.String((*byte)(unsafe.Pointer(uintptr(64))), 30)]))
	}},
	{"locked", func() { locked(16) }},
	{"map loop", func() {
		for k := range shared {
			if k%7 == 3 {
				load(80)
			}
		}
	}},
	{"iterator", func() {
		for k := range maps.Keys(shared) {
			store(88, k)
		}
	}},
	{"sort", func() {
		s := []int{5, 2, 9, 1}
		sort.Slice(s, func(i, j int) bool { return load(96) < s[j] })
	}},
	{"slices", func() { slices.SortFunc([]int{5, 2, 9, 1}, func(a, b int) int { return load(104) }) }},
	{"strings", func() { strings.Map(func(r rune) rune { return rune(load(112)) }, "text") }},
	{"stringer", func() { _ = fmt.Sprint(shy{120}); load(128) }},
	{"reflect", func() { reflect.ValueOf(shy{136}).MethodByName("Look").Call([]reflect.Value{reflect.ValueOf(4)}) }},
	{"once", func() { var o sync.Once; defer o.Do(func() { panic("twice") }); o.Do(func() { load(144) }) }},
	{"plain panic", func() { panic(fmt.Errorf("plain %d", 7)) }},
	{"nil", func() { var p *point; kept.Store(int64(p.w)) }},
	{"nil whole", func() { var p *[700]int; q := *p; kept.Store(int64(q[int(kept.Load())&7])) }},
}

func main() {
	type result struct{ who, where, says string }
	var first []result
	for _, r := range recoverers {
		for _, f := range faults {
			first = append(first, result{r.name, f.name, r.with(f.f)})
			fmt.Printf("%s, %s: %s\n", r.name, f.name, first[len(first)-1].says)
		}
	}
	var stop atomic.Bool
	var collecting, working sync.WaitGroup
	collecting.Go(func() {
		for !stop.Load() {
			runtime.GC()
		}
	})
	var differed atomic.Int64
	for range 3 {
		working.Go(func() {
			for range 60 {
				i := 0
				for _, r := range recoverers {
					for _, f := range faults {
						if got := r.with(f.f); got != first[i].says && differed.Add(1) < 5 {
							fmt.Printf("differed: %s, %s: %s\n", r.name, f.name, got)
						}
						i++
					}
				}
			}
		})
	}
	working.Wait()
	stop.Store(true)
	collecting.Wait()
	fmt.Println("differed", differed.Load())
	if len(os.Args) > 1 {
		defer handle(new(string))
		store(1<<20, 1)
	}
}
