package main

import (
	"errors"
	"fmt"
	"iter"
	"runtime"
	"sync"
)

func named(where string) {
	if r := recover(); r != nil {
		fmt.Println(where, "recovered", r)
	}
}

type T struct{ name string }

func (t *T) recovers() {
	if r := recover(); r != nil {
		fmt.Println(t.name, "recovered", r)
	}
}

type recoverer interface{ recovers() }

func generic[V any](v V) {
	if r := recover(); r != nil {
		fmt.Println("generic", v, "recovered", r)
	}
}

func throughNamed(f func()) (out string) {
	out = "returned"
	defer named("named")
	f()
	return "finished"
}

func throughMethod(f func()) (out string) {
	out = "returned"
	defer (&T{"method"}).recovers()
	f()
	return "finished"
}

func throughInterface(f func()) (out string) {
	out = "returned"
	var r recoverer = &T{"interface"}
	defer r.recovers()
	f()
	return "finished"
}

func throughGeneric(f func()) (out string) {
	out = "returned"
	defer generic(7)
	f()
	return "finished"
}

func makeRecoverer(where string) func() {
	return func() {
		if r := recover(); r != nil {
			fmt.Println(where, "recovered", r)
		}
	}
}

func throughValue(f func()) (out string) {
	out = "returned"
	d := makeRecoverer("value")
	defer d()
	f()
	return "finished"
}

func throughLiteral(f func()) (out string) {
	out = "returned"
	defer func() {
		if r := recover(); r != nil {
			fmt.Println("literal recovered", r)
			out += " after a recovery"
		}
	}()
	f()
	return "finished"
}

func cleans(f func()) {
	defer fmt.Println("cleaned")
	f()
}

var ways = []func(func()) string{throughLiteral, throughNamed, throughMethod, throughInterface, throughGeneric, throughValue}

func panics(v any) func() { return func() { panic(v) } }

func nested() {
	for i, outer := range ways {
		for j, inner := range ways {
			got := outer(func() {
				cleans(func() {
					fmt.Println(i, j, inner(func() { cleans(panics("first")) }))
					cleans(panics("second"))
				})
			})
			fmt.Println(i, j, got)
		}
	}
}

func beneathARunningPanic(way func(func()) string) {
	fmt.Println(throughLiteral(func() {
		defer func() {
			fmt.Println("while panicking:", way(panics("inner")))
		}()
		panic("outer")
	}))
	func() {
		defer func() { fmt.Println("replaced by", recover()) }()
		defer func() {
			fmt.Println("while panicking:", way(panics("inner")))
			panic("again")
		}()
		panic("outer")
	}()
}

func seq(yield func(int) bool) {
	defer fmt.Println("seq done")
	for i := range 3 {
		if !yield(i) {
			return
		}
	}
}

func inARange(d func(string)) (out string) {
	out = "returned"
	defer d("range's function")
	for i := range seq {
		defer fmt.Println("waiting", i)
		if i == 2 {
			panic("in the range")
		}
	}
	return "finished"
}

func deferredInARange(d func(string)) (out string) {
	out = "returned"
	for i := range seq {
		defer d(fmt.Sprint("range body ", i))
		defer fmt.Println("waiting", i)
		if i == 1 {
			panic("in the range")
		}
	}
	return "finished"
}

func literalInARange() (out string) {
	out = "returned"
	for i := range seq {
		defer func() { fmt.Println("range literal", i, recover()) }()
		if i == 1 {
			panic("in the range")
		}
	}
	return "finished"
}

func fault() {
	var t *T
	fmt.Println(t.name)
}

func pulled(way func(func()) string) {
	next, stop := iter.Pull(func(yield func(string) bool) {
		if !yield(way(panics("before"))) {
			return
		}
		way(func() {
			yield("yielded beneath")
			panic("after a yield")
		})
		yield(way(panics("last")))
	})
	defer stop()
	for {
		v, ok := next()
		if !ok {
			break
		}
		fmt.Println(v)
	}
}

func pullIn(outer, inner func(func()) string) {
	fmt.Println(outer(func() {
		pulled(inner)
		next, stop := iter.Pull(func(yield func(int) bool) {
			defer fmt.Println("the sequence's own")
			yield(1)
			panic("out of the sequence")
		})
		defer stop()
		next()
		next()
	}))
}

func exits(first, second func(func()) string) {
	var wg sync.WaitGroup
	wg.Add(1)
	go func() {
		defer wg.Done()
		defer func() { fmt.Println("last", recover()) }()
		defer func() { fmt.Println(second(panics("second in Goexit"))) }()
		defer func() { fmt.Println(first(panics("first in Goexit"))) }()
		runtime.Goexit()
	}()
	wg.Wait()
	wg.Add(1)
	go func() {
		defer wg.Done()
		defer named("a panic over Goexit")
		defer panic("over Goexit")
		runtime.Goexit()
	}()
	wg.Wait()
	wg.Add(1)
	go func() {
		defer wg.Done()
		first(func() { second(runtime.Goexit); fmt.Println("not reached") })
		fmt.Println("not reached")
	}()
	wg.Wait()
}

var quiet int

func quietly() {
	if recover() != nil {
		quiet++
	}
}

func recoverAndPanicAgain(i int) (err error) {
	defer func() {
		if r := recover(); r != nil {
			err = r.(error)
		}
	}()
	func() {
		d := quietly
		defer d()
		panic(i)
	}()
	defer func() { panic(errors.New(fmt.Sprint("again ", i))) }()
	panic("replaced")
}

func deep(n int) {
	if n == 0 {
		panic("deep")
	}
	defer func() { quiet++ }()
	deep(n - 1)
}

func main() {
	nested()
	for _, w := range ways {
		beneathARunningPanic(w)
		fmt.Println(w(fault))
		fmt.Println(w(func() { cleans(fault) }))
		fmt.Println(w(func() { deep(200) }))
		pulled(w)
	}
	for _, d := range []func(string){named, func(s string) { fmt.Println("literal", s, recover()) }} {
		fmt.Println(inARange(d))
		fmt.Println(deferredInARange(d))
	}
	fmt.Println(literalInARange())
	pairs := []func(func()) string{throughLiteral, throughValue}
	for _, a := range pairs {
		for _, b := range pairs {
			pullIn(a, b)
			exits(a, b)
		}
	}
	var err error
	var before, after runtime.MemStats
	runtime.GC()
	runtime.ReadMemStats(&before)
	for i := range 20000 {
		err = recoverAndPanicAgain(i)
	}
	runtime.GC()
	runtime.ReadMemStats(&after)
	fmt.Println(err, quiet, after.HeapAlloc < before.HeapAlloc+1<<20)
}
