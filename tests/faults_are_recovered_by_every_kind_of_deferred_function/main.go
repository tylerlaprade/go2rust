package main

import (
	"fmt"
	"os"
	"runtime"
	"slices"
	"sync"
	"unsafe"

	"faults/stop"
)

var kept int

type stopper interface{ Fault(*string) }

type shy struct{}

func (shy) String() string { return fmt.Sprint(load(16)) }

type loud struct{}

func (loud) Error() string {
	defer runtime.KeepAlive(0)
	return fmt.Sprint(load(24))
}

//go:noinline
func load(at uintptr) int {
	kept = *(*int)(unsafe.Pointer(at))
	return kept
}

func elsewhere(f func()) (said string) {
	defer stop.Fault(&said)
	f()
	return "went on"
}

func method(f func()) (said string) {
	defer stop.Keeper{Name: "method"}.Fault(&said)
	f()
	return "went on"
}

func methodValue(f func()) (said string) {
	h := stop.Keeper{Name: "value"}.Fault
	defer h(&said)
	f()
	return "went on"
}

func methodExpression(f func()) (said string) {
	defer stop.Keeper.Fault(stop.Keeper{Name: "expression"}, &said)
	f()
	return "went on"
}

func throughInterface(f func()) (said string) {
	var s stopper = &stop.Keeper{Name: "interface"}
	defer s.Fault(&said)
	f()
	return "went on"
}

func generic(f func()) (said string) {
	defer stop.Any([2]string{"generic", "call"}, &said)
	f()
	return "went on"
}

func once(yield func(int) bool) {
	defer func() { fmt.Print("[iterator done]") }()
	_ = yield(1) && yield(2)
}

func inRange(f func()) (said string) {
	for i := range once {
		defer stop.Fault(&said)
		if i == 2 {
			f()
		}
	}
	return "went on"
}

func rangeRecovers(f func()) (said string) {
	for range once {
		func() {
			defer stop.Fault(&said)
			f()
		}()
	}
	return
}

func repanics(f func()) (said string) {
	defer stop.Fault(&said)
	defer func() { panic(fmt.Sprint("again ", recover())) }()
	f()
	return "went on"
}

func inDeferredCall(f func()) (said string) {
	defer stop.Fault(&said)
	defer f()
	return "returned"
}

func recursive(n int, said *string) {
	if n > 0 {
		recursive(n-1, said)
		return
	}
	*said += fmt.Sprint(" inner: ", recover())
}

func onlyDirectly(f func()) (said string) {
	defer stop.Fault(&said)
	defer recursive(1, &said)
	f()
	return "went on"
}

func onAGoroutine(body func(said *string)) (said string) {
	var ends sync.WaitGroup
	ends.Add(1)
	go func() {
		defer ends.Done()
		defer func() { said += " ended" }()
		body(&said)
		said += " went on"
	}()
	ends.Wait()
	return
}

func exitsAfter(f func()) string {
	return onAGoroutine(func(said *string) {
		*said += elsewhere(f)
		runtime.Goexit()
	})
}

func exitsDuring(f func()) string {
	return onAGoroutine(func(said *string) {
		defer stop.Fault(said)
		func() {
			defer runtime.Goexit()
			f()
		}()
	})
}

func exitInterrupted(f func()) string {
	return onAGoroutine(func(said *string) {
		func() {
			defer func() {
				defer stop.Fault(said)
				f()
			}()
			runtime.Goexit()
		}()
	})
}

func exitGoesOn(f func()) string {
	return onAGoroutine(func(said *string) {
		defer stop.Fault(said)
		defer f()
		runtime.Goexit()
	})
}

var recoverers = []struct {
	name string
	with func(func()) string
}{
	{"elsewhere", elsewhere}, {"method", method}, {"method value", methodValue},
	{"method expression", methodExpression}, {"interface", throughInterface}, {"generic", generic},
	{"in a range", inRange}, {"range recovers", rangeRecovers}, {"panics again", repanics},
	{"in a deferred call", inDeferredCall}, {"only directly", onlyDirectly}, {"exits after", exitsAfter},
	{"exits during", exitsDuring}, {"exit interrupted", exitInterrupted}, {"exit goes on", exitGoesOn},
}

var mu sync.Mutex

func locked(f func()) {
	mu.Lock()
	defer mu.Unlock()
	f()
}

var faults = []struct {
	name string
	f    func()
}{
	{"none", func() {}},
	{"load", func() { fmt.Println(load(16)) }},
	{"load in the literal", func() { fmt.Println(*(*int)(unsafe.Pointer(uintptr(32)))) }},
	{"locked", func() { locked(func() { load(40) }) }},
	{"sort", func() { slices.SortFunc([]int{3, 1, 2}, func(a, b int) int { return load(48) }) }},
	{"panic", func() { panic("plain") }},
}

func main() {
	fmt.Println(fmt.Sprint(shy{}, loud{}))
	fmt.Printf("%v %d %s\n", shy{}, 7, loud{})
	for _, r := range recoverers {
		for _, f := range faults {
			fmt.Printf("%s, %s: %s\n", r.name, f.name, r.with(f.f))
			mu.Lock()
			mu.Unlock()
		}
	}
	if len(os.Args) > 1 {
		locked(func() { load(56) })
	}
}
