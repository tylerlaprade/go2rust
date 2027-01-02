package main

import (
	"errors"
	"fmt"
	"iter"
	"reflect"
	"runtime"
	"slices"
	"sort"
	"sync"
	"sync/atomic"
	"time"
	"unique"
)

func after(name string, use func(), do func()) {
	defer func() {
		r := recover()
		fmt.Println(name, "recovered:", r)
		use()
		fmt.Println(name, "used")
	}()
	do()
}

type loud struct{ n int }

func (l loud) String() string { panic(fmt.Sprint("loud ", l.n)) }

func sequence(end string) iter.Seq[int] {
	return func(yield func(int) bool) {
		defer fmt.Println("sequence deferred", end)
		yield(1)
		switch end {
		case "panics":
			panic("in sequence")
		case "exits":
			runtime.Goexit()
		}
	}
}

func outside(end string) {
	next, stop := iter.Pull(sequence(end))
	defer func() {
		fmt.Println("pull", end, recover())
		fmt.Println(next())
		stop()
	}()
	fmt.Println(next())
	fmt.Println(next())
}

var cases = []func(){
	func() {
		var v atomic.Value
		v.Store(1)
		after("value store", func() { fmt.Println(v.Load()) }, func() { v.Store("x") })
	},
	func() {
		var v, w atomic.Value
		after("value nil", func() { w.Store(2); fmt.Println(w.Load()) }, func() { v.Store(nil) })
	},
	func() {
		var v atomic.Value
		v.Store(1)
		after("value swap", func() { fmt.Println(v.Swap(3)) }, func() { v.Swap("x") })
	},
	func() {
		var v atomic.Value
		v.Store(1)
		after("value cas", func() { fmt.Println(v.CompareAndSwap(1, 2)) }, func() { v.CompareAndSwap("x", "y") })
	},
	func() {
		var v atomic.Value
		v.Store([]int{1})
		after("value uncomparable", func() { fmt.Println(v.Load()) }, func() { v.CompareAndSwap([]int{1}, []int{2}) })
	},
	func() {
		after("unique", func() { fmt.Println(unique.Make[any](1).Value()) }, func() { unique.Make[any]([]int{1}) })
	},
	func() {
		var m sync.Map
		m.Store(1, 2)
		after("sync map", func() { m.Store(3, 4); fmt.Println(m.Load(3)) }, func() { m.LoadOrStore([]int{1}, 2) })
		after("sync map range", func() { m.Delete(1); fmt.Println(m.Load(1)) }, func() { m.Range(func(k, v any) bool { panic("range") }) })
	},
	func() {
		m := map[any]int{1: 1}
		after("map write", func() { m[2] = 2; fmt.Println(len(m)) }, func() { m[[]int{1}] = 2 })
		after("map read", func() { delete(m, 1); fmt.Println(len(m)) }, func() { _ = m[[]int{1}] })
	},
	func() {
		a, b := make(chan int, 1), make(chan int, 1)
		b <- 1
		close(a)
		after("select", func() { fmt.Println(<-b, len(a)) }, func() {
			select {
			case a <- 1:
			case b <- 2:
			}
		})
		after("close twice", func() { fmt.Println(<-a) }, func() { close(a) })
		c := make(chan int)
		go func() { time.Sleep(5 * time.Millisecond); close(c) }()
		after("parked send", func() { fmt.Println(<-c) }, func() { c <- 1 })
	},
	func() {
		c := make(chan int, 1)
		v := reflect.ValueOf(c)
		close(c)
		after("reflect send", func() { x, ok := v.Recv(); fmt.Println(x, ok) }, func() { v.Send(reflect.ValueOf(1)) })
		after("reflect call", func() { fmt.Println(v.Len()) }, func() { reflect.ValueOf(func(int) { panic("called") }).Call([]reflect.Value{reflect.ValueOf(1)}) })
		f := reflect.MakeFunc(reflect.TypeFor[func()](), func([]reflect.Value) []reflect.Value { panic("made") })
		after("reflect made", func() { fmt.Println(f.Kind()) }, func() { f.Interface().(func())() })
	},
	func() { outside("ends") },
	func() { outside("panics") },
	func() {
		done := make(chan bool)
		go func() { defer close(done); outside("exits") }()
		<-done
	},
	func() {
		calls := 0
		p := sync.Pool{New: func() any {
			calls++
			if calls == 1 {
				panic("new")
			}
			return calls
		}}
		after("pool", func() { fmt.Println(p.Get()) }, func() { p.Get() })
	},
	func() {
		s := []int{3, 1, 2}
		after("sort func", func() { slices.Sort(s); fmt.Println(s) }, func() { slices.SortFunc(s, func(a, b int) int { panic("compare") }) })
		after("sort slice", func() { sort.Ints(s); fmt.Println(s) }, func() { sort.Slice(s, func(i, j int) bool { panic("less") }) })
	},
	func() {
		var w sync.WaitGroup
		after("wait group", func() { w.Add(1); w.Wait(); fmt.Println("waited") }, func() { w.Add(-1) })
	},
	func() {
		var once sync.Once
		after("once", func() { once.Do(func() { fmt.Println("again") }) }, func() { once.Do(func() { panic("once") }) })
		f := sync.OnceFunc(func() { panic(errors.New("once func")) })
		after("once func", func() { after("once func again", func() {}, f) }, f)
	},
	func() {
		fmt.Println(loud{1})
		fmt.Printf("%v %d %s\n", loud{2}, loud{3}, errors.New("fine"))
	},
	func() {
		done := make(chan bool)
		var once sync.Once
		go func() {
			defer close(done)
			defer func() { once.Do(func() { fmt.Println("not again") }); fmt.Println("exiting", recover()) }()
			once.Do(func() { defer fmt.Println("inner"); runtime.Goexit() })
		}()
		<-done
	},
	func() {
		var mu sync.RWMutex
		after("lock held", func() { mu.Lock(); mu.Unlock(); fmt.Println("free") }, func() {
			mu.RLock()
			defer mu.RUnlock()
			var p *loud
			fmt.Println(p.n)
		})
	},
	func() {
		var w sync.WaitGroup
		for i := range 8 {
			w.Add(1)
			go func() {
				defer w.Done()
				for j := range 200 {
					func() {
						defer func() {
							time.Sleep(time.Microsecond)
							runtime.Gosched()
							if r := recover(); r != i*1000+j {
								fmt.Println("wrong", r, i, j)
							}
						}()
						defer runtime.Gosched()
						panic(i*1000 + j)
					}()
				}
			}()
		}
		w.Wait()
		fmt.Println("moved")
	},
}

func main() {
	for i, run := range cases {
		fmt.Println("case", i)
		run()
	}
}
