package main

import (
	"errors"
	"fmt"
	"reflect"
	"runtime"
	"sync"
	"sync/atomic"
	"unique"
	"unsafe"
)

type server struct {
	mu    sync.Mutex
	rw    sync.RWMutex
	wg    sync.WaitGroup
	once  sync.Once
	hits  atomic.Int64
	ready atomic.Bool
	last  atomic.Value
	next  atomic.Pointer[server]
}

type namer interface{ Name() string }
type other struct{}

var kept []sync.Mutex

func caught(f func()) (err any) {
	defer func() { err = recover() }()
	f()
	return nil
}

func try(name string, f func()) {
	fmt.Println(name, caught(f))
}

func callers() []uintptr {
	pcs := make([]uintptr, 3)
	return pcs[:runtime.Callers(2, pcs)]
}

type pair[A, B any] struct {
	a A
	b B
}

func show(x any) {
	t := reflect.TypeOf(x)
	fmt.Printf("%T size %d align %d:", x, t.Size(), t.Align())
	for i := range t.NumField() {
		f := t.Field(i)
		fmt.Printf(" %s %v %d %s;", f.Name, f.Type, f.Offset, f.PkgPath)
	}
	fmt.Println()
}

func shapes() {
	show(pair[int8, sync.Mutex]{})
	show(pair[int8, atomic.Int64]{})
	show(pair[int8, atomic.Int32]{})
	show(pair[int8, atomic.Bool]{})
	show(pair[int8, unique.Handle[string]]{})
	show(pair[int8, atomic.Pointer[int]]{})
	show(sync.Mutex{})
	show(sync.RWMutex{})
	show(sync.WaitGroup{})
	show(sync.Once{})
	show(sync.Pool{})
	show(sync.Map{})
	show(sync.Cond{})
	show(atomic.Int32{})
	show(atomic.Int64{})
	show(atomic.Uintptr{})
	show(atomic.Bool{})
	show(atomic.Value{})
	show(atomic.Pointer[int]{})
	show(unique.Make(1))
	show(runtime.Frame{})
	show(runtime.Frames{})
	show(runtime.Func{})
	show(runtime.MemProfileRecord{})
	show(runtime.BlockProfileRecord{})
	show(runtime.StackRecord{})
	show(runtime.PanicNilError{})
	show(runtime.TypeAssertionError{})
	show(runtime.Pinner{})
	show(runtime.Cleanup{})
	fmt.Println(sync.Mutex{}, sync.RWMutex{}, sync.WaitGroup{}, sync.Once{}, atomic.Int32{}, atomic.Bool{}, atomic.Value{}, atomic.Pointer[int]{}, runtime.Pinner{}, runtime.Cleanup{}, runtime.PanicNilError{})
	var n atomic.Int64
	n.Store(5)
	fmt.Printf("%v %+v\n", n, n)
}

func main() {
	shapes()
	var s server
	fmt.Printf("%+v\n", &s)
	s.mu.Lock()
	s.rw.RLock()
	s.rw.RLock()
	s.wg.Add(3)
	s.once.Do(func() { fmt.Println("in once", s.once) })
	s.hits.Store(5)
	s.ready.Store(true)
	s.last.Store("x")
	fmt.Printf("%+v\n%v\n", &s, s.mu)
	fmt.Printf("%#v\n", s.mu)
	fmt.Println(reflect.ValueOf(&s).Elem().Field(0).Field(1).Field(0).Int(), unsafe.Sizeof(s), reflect.TypeOf(s).Size())
	var t server
	fmt.Println(reflect.DeepEqual(&s, &t), reflect.DeepEqual(&server{}, &t), s.mu == t.mu, t.mu == sync.Mutex{})
	s.mu.Unlock()
	s.rw.RUnlock()
	s.rw.RUnlock()
	s.rw.Lock()
	fmt.Println(s.rw)
	s.rw.Unlock()
	s.wg.Add(-3)
	fmt.Println(s.rw, s.wg, s.mu == t.mu)

	var wg sync.WaitGroup
	wg.Add(1)
	var done sync.WaitGroup
	for range 4 {
		done.Go(func() { wg.Wait() })
	}
	for reflect.ValueOf(&wg).Elem().Field(1).Field(2).Uint() != 1<<32+4 {
		runtime.Gosched()
	}
	fmt.Println(wg)
	try("misuse", func() {
		var w sync.WaitGroup
		w.Add(-1)
	})
	wg.Done()
	done.Wait()
	fmt.Println(wg, done)
	try("overflow", func() {
		var w sync.WaitGroup
		w.Add(1 << 31)
	})

	c := sync.NewCond(&s.mu)
	c.Signal()
	d := *c
	fmt.Println(c.L == d.L)
	try("signal", d.Signal)
	try("broadcast", d.Broadcast)
	try("wait", d.Wait)
	try("original", c.Broadcast)

	keys := map[any]int{sync.Mutex{}: 1, atomic.Int32{}: 2, runtime.StackRecord{}: 3}
	fmt.Println(keys[sync.Mutex{}], keys[atomic.Int32{}], keys[runtime.StackRecord{}], len(keys))
	try("key", func() { keys[sync.Pool{}]++ })
	try("map key", func() { keys[sync.Map{}]++ })
	for _, x := range []any{sync.Mutex{}, sync.RWMutex{}, sync.WaitGroup{}, sync.Once{}, sync.Pool{}, sync.Map{}, sync.Cond{}, atomic.Value{}, unique.Handle[int]{}, runtime.Frames{}, runtime.Pinner{}} {
		fmt.Printf("%T %v %+v\n", x, reflect.TypeOf(x).Comparable(), x)
	}
	pools := append([]sync.Pool(nil), sync.Pool{}, sync.Pool{}, sync.Pool{})
	conds := append([]sync.Cond(nil), sync.Cond{}, sync.Cond{}, sync.Cond{})
	muts := append([]sync.Mutex(nil), sync.Mutex{}, sync.Mutex{}, sync.Mutex{})
	kept = muts
	fmt.Println(cap(pools), cap(conds), cap(muts))

	var v any = 3
	e1 := caught(func() { _ = v.(string) })
	e2 := caught(func() { _ = v.(string) })
	e3 := caught(func() { _ = v.(namer) })
	e4 := caught(func() { _ = any(nil).(namer) })
	e5 := caught(func() { _ = error(errors.New("x")).(interface{ Is(error) bool }) })
	e6 := caught(func() { _ = any(nil).(other) })
	e7 := caught(func() {
		type other struct{}
		_ = any(other{}).(interface{ Name() string })
	})
	e8 := caught(func() {
		var o any = other{}
		type other struct{}
		_ = o.(other)
	})
	for _, e := range []any{e1, e3, e4, e5, e6, e7, e8} {
		fmt.Println(e)
	}
	a1, a2, a3 := e1.(*runtime.TypeAssertionError), e2.(*runtime.TypeAssertionError), e3.(*runtime.TypeAssertionError)
	fmt.Println(*a1 == *a2, *a1 == *a3, reflect.DeepEqual(a1, a2), reflect.DeepEqual(a1, a3), reflect.ValueOf(a3).Elem().Field(3), reflect.ValueOf(a3).Elem().Field(0).IsNil())
	try("zero", func() { fmt.Println((&runtime.TypeAssertionError{}).Error()) })

	pcs := callers()
	fmt.Println(runtime.FuncForPC(pcs[0]) == runtime.FuncForPC(pcs[0]))
	f1, more := runtime.CallersFrames(pcs[:1]).Next()
	f2, _ := runtime.CallersFrames(pcs).Next()
	fmt.Println(f1 == f2, f1.Function, more)
	fs := runtime.CallersFrames(append(pcs[:1:1], 1, 2))
	_, more = fs.Next()
	fmt.Println(more)
	_, more = fs.Next()
	fmt.Println(more)
	fmt.Println(reflect.TypeFor[runtime.BlockProfileRecord]().Field(2).Anonymous, reflect.TypeFor[runtime.Pinner]().Field(0).Anonymous)

	locker := reflect.TypeFor[sync.Locker]()
	for _, t := range []reflect.Type{reflect.TypeFor[sync.WaitGroup](), reflect.TypeFor[sync.Mutex](), reflect.TypeFor[atomic.Int64]()} {
		for i := range t.NumField() {
			f := t.Field(i)
			fmt.Println(t, f.Name, f.Type, f.Type.PkgPath(), reflect.PointerTo(f.Type).Implements(locker), reflect.PointerTo(f.Type).NumMethod())
		}
	}
	var pin, none runtime.Pinner
	n := new(int)
	pin.Pin(n)
	cp := pin
	fmt.Println(pin == none, cp == pin)
	pin.Unpin()
	fmt.Println(pin == none)

	var entries sync.Map
	entries.Store("a", 1)
	inner := reflect.ValueOf(&entries).Elem().Field(1)
	trie := reflect.NewAt(inner.Type(), inner.Addr().UnsafePointer())
	for i := range trie.NumMethod() {
		fmt.Println(trie.Type().Method(i).Name, trie.Type().Method(i).Type)
	}
	key := reflect.ValueOf(any("a"))
	fmt.Println(trie.MethodByName("Load").Call([]reflect.Value{key})[0], trie.MethodByName("Load").Call([]reflect.Value{reflect.ValueOf(2)})[1])
	trie.MethodByName("Store").Call([]reflect.Value{key, reflect.ValueOf([]int{3})})
	entries.Range(func(k, v any) bool { fmt.Println(k, v); return true })
	trie.MethodByName("Range").Call([]reflect.Value{reflect.ValueOf(func(k, v any) bool { fmt.Println("range", k, v); return true })})
	trie.MethodByName("All").Call(nil)[0].Call([]reflect.Value{reflect.ValueOf(func(k, v any) bool { fmt.Println("all", k, v); return false })})
	trie.MethodByName("Delete").Call([]reflect.Value{key})
	fmt.Println(entries.Load("a"))
}
