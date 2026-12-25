package main

import (
	"errors"
	"fmt"
	"reflect"
	"runtime"
	"sync"
	"sync/atomic"
	"unique"
)

type loader interface{ Load() int64 }

type locked struct {
	sync.Mutex
	n int
}

type waiting struct {
	*sync.WaitGroup
}

type counted struct {
	atomic.Int64
}

type point struct{ x, y int }

type tree struct {
	atomic.Pointer[tree]
	unique.Handle[point]
}

func show(v any) {
	t := reflect.TypeOf(v)
	fmt.Printf("%s %s %d\n", t, t.Kind(), t.NumMethod())
	for i := 0; i < t.NumMethod(); i++ {
		m := t.Method(i)
		fmt.Println("  ", m.Name, m.Type, reflect.ValueOf(v).Method(i).Type())
	}
}

func counts[T any]() {
	for _, t := range []reflect.Type{reflect.TypeFor[*T](), reflect.TypeFor[T]()} {
		fmt.Printf("%s %s %d\n", t, t.Kind(), t.NumMethod())
		for i := 0; i < t.NumMethod(); i++ {
			m := t.Method(i)
			fmt.Println("  ", m.Name, m.Type.NumIn(), m.Type.NumOut())
		}
	}
}

func both[T any]() {
	show(new(T))
	show(*new(T))
}

func recovered(f func()) (v any) {
	defer func() { v = recover() }()
	f()
	return nil
}

func main() {
	both[sync.Mutex]()
	both[sync.RWMutex]()
	both[sync.WaitGroup]()
	both[sync.Once]()
	both[sync.Pool]()
	both[sync.Map]()
	both[sync.Cond]()
	show(new(sync.RWMutex).RLocker())
	both[atomic.Bool]()
	both[atomic.Int32]()
	both[atomic.Int64]()
	both[atomic.Uint32]()
	both[atomic.Uint64]()
	counts[atomic.Uintptr]()
	both[atomic.Value]()
	both[atomic.Pointer[int]]()
	both[atomic.Pointer[sync.Once]]()
	both[unique.Handle[string]]()
	counts[runtime.BlockProfileRecord]()
	both[runtime.Cleanup]()
	both[runtime.Frame]()
	both[runtime.Frames]()
	counts[runtime.Func]()
	counts[runtime.MemProfileRecord]()
	both[runtime.MemStats]()
	both[runtime.PanicNilError]()
	both[runtime.Pinner]()
	counts[runtime.StackRecord]()
	both[runtime.TypeAssertionError]()
	var s []int
	var p *int
	var m map[int]int
	var c chan int
	var a any = "text"
	zero := 0
	show(recovered(func() { _ = s[zero] }))
	show(recovered(func() { _ = *p }))
	show(recovered(func() { _ = 1 / zero }))
	show(recovered(func() { m[1] = 1 }))
	show(recovered(func() { close(c) }))
	show(recovered(func() { _ = a.(int) }))
	show(recovered(func() { panic(nil) }))
	show(recovered(func() { _ = map[any]int{func() {}: 1} }))
	show(errors.New("made"))
	bounds()
	both[locked]()
	both[waiting]()
	both[counted]()
	both[atomic.Pointer[point]]()
	both[unique.Handle[point]]()
	both[tree]()
	assertions()
	calls()
}

func fields(v any) {
	r := reflect.ValueOf(v)
	fmt.Println(v, r.Type(), r.Type().PkgPath(), r.Type().Comparable())
	for i := 0; i < r.NumField(); i++ {
		f := r.Type().Field(i)
		fmt.Println("  ", f.Name, f.Type, f.Type.Kind(), f.Type.PkgPath(), f.Offset, f.IsExported())
	}
}

func bounds() {
	s := make([]int, 3, 5)
	low, high, over := -1, 4, 9
	for _, f := range []func(){
		func() { _ = s[over] },
		func() { _ = s[low] },
		func() { _ = s[:over] },
		func() { _ = s[:low] },
		func() { _ = s[high:] },
		func() { _ = s[low:] },
		func() { _ = s[:1:over] },
		func() { _ = s[:high:3] },
		func() { _ = s[high:3:5] },
		func() { _ = [4]int(s) },
		func() { _ = "text"[over] },
		func() { _ = "text"[over:] },
	} {
		v := recovered(f)
		fmt.Printf("%v\n   %+v\n", v, reflect.ValueOf(v))
	}
	first, second := recovered(func() { _ = s[over] }), recovered(func() { _ = s[over] })
	fmt.Println(first == second, first == recovered(func() { _ = s[low] }))
	fields(first)

}

func attempt(name string, f func()) {
	defer func() { fmt.Println(name, "->", recover()) }()
	f()
}

func assertions() {
	_, ok := any(new(sync.Once)).(interface{ Do(func()) })
	fmt.Println("Once.Do", ok)
	_, ok = any(sync.Once{}).(interface{ Do(func()) })
	fmt.Println("Once value", ok)
	_, ok = any(new(sync.Once)).(interface{ Do() })
	fmt.Println("Once.Do()", ok)
	_, ok = any(new(sync.RWMutex)).(sync.Locker)
	fmt.Println("RWMutex Locker", ok)
	_, ok = any(&locked{}).(sync.Locker)
	fmt.Println("locked Locker", ok)
	_, ok = any(waiting{}).(interface{ Go(func()) })
	fmt.Println("waiting.Go", ok)
	_, ok = any(new(runtime.Frames)).(interface{ Next() (runtime.Frame, bool) })
	fmt.Println("Frames.Next", ok)
	_, ok = any(unique.Make(point{1, 2})).(interface{ Value() point })
	fmt.Println("Handle.Value", ok)
	_, ok = any(new(atomic.Pointer[point])).(interface{ Load() *point })
	fmt.Println("Pointer.Load", ok)
	attempt("value", func() { _ = any(sync.WaitGroup{}).(interface{ Done() }) })
	attempt("missing", func() { _ = any(new(sync.Once)).(sync.Locker) })
	attempt("signature", func() { _ = any(new(atomic.Int32)).(loader) })
	attempt("handle", func() { _ = any(unique.Make(1)).(loader) })
}

func calls() {
	n := &atomic.Int64{}
	n.Store(7)
	var l loader = n
	fmt.Println(l.Load())

	v := reflect.ValueOf(n)
	fmt.Println(v.MethodByName("Add").Call([]reflect.Value{reflect.ValueOf(int64(5))})[0].Int(), n.Load())
	for i := 0; i < v.NumMethod(); i++ {
		if v.Type().Method(i).Name == "Swap" {
			fmt.Println(v.Method(i).Call([]reflect.Value{reflect.ValueOf(int64(40))})[0], n.Load())
		}
	}
	add := v.Type().Method(0)
	fmt.Println(add.Name, add.Func.Call([]reflect.Value{v, reflect.ValueOf(int64(2))})[0], n.Load())

	c := &counted{}
	reflect.ValueOf(c).MethodByName("Store").Call([]reflect.Value{reflect.ValueOf(int64(9))})
	fmt.Println(c.Load(), any(c).(loader).Load())

	m := &locked{}
	reflect.ValueOf(m).MethodByName("Lock").Call(nil)
	fmt.Println(m.TryLock(), reflect.ValueOf(m).MethodByName("TryLock").Call(nil)[0])
	reflect.ValueOf(m).MethodByName("Unlock").Call(nil)
	fmt.Println(m.TryLock())

	rw := new(sync.RWMutex)
	reader := rw.RLocker()
	reflect.ValueOf(reader).MethodByName("Lock").Call(nil)
	fmt.Println(rw.TryLock(), rw.TryRLock())
	rw.RUnlock()
	reader.Unlock()
	fmt.Println(rw.TryLock())
	fmt.Println(reflect.TypeOf(reader).Elem(), reflect.TypeOf(reader).Elem().Kind(), rw.RLocker() == reader)

	w := waiting{new(sync.WaitGroup)}
	ran := 0
	reflect.ValueOf(w).MethodByName("Go").Call([]reflect.Value{reflect.ValueOf(func() { ran++ })})
	reflect.ValueOf(w).MethodByName("Wait").Call(nil)
	var once sync.Once
	for range 3 {
		reflect.ValueOf(&once).MethodByName("Do").Call([]reflect.Value{reflect.ValueOf(func() { ran += 10 })})
	}
	fmt.Println(ran)

	var kept sync.Map
	reflect.ValueOf(&kept).MethodByName("Store").Call([]reflect.Value{reflect.ValueOf("k"), reflect.ValueOf(3)})
	got := reflect.ValueOf(&kept).MethodByName("Load").Call([]reflect.Value{reflect.ValueOf("k")})
	fmt.Println(got[0], got[1])

	h := unique.Make(point{3, 4})
	fmt.Println(reflect.ValueOf(h).MethodByName("Value").Call(nil)[0], any(&h).(interface{ Value() point }).Value())

	p := &atomic.Pointer[point]{}
	reflect.ValueOf(p).MethodByName("Store").Call([]reflect.Value{reflect.ValueOf(&point{5, 6})})
	fmt.Println(*p.Load())

	var box atomic.Value
	reflect.ValueOf(&box).MethodByName("Store").Call([]reflect.Value{reflect.ValueOf("boxed")})
	fmt.Println(box.Load())

	pcs := make([]uintptr, 1)
	frames := any(runtime.CallersFrames(pcs[:runtime.Callers(1, pcs)])).(interface {
		Next() (runtime.Frame, bool)
	})
	frame, more := frames.Next()
	fmt.Println(frame.Function, more)
	fmt.Println(reflect.ValueOf(runtime.FuncForPC(frame.PC)).MethodByName("Name").Call(nil)[0])

	fmt.Println(reflect.ValueOf(new(atomic.Int32)).MethodByName("Missing").IsValid())

	func() {
		defer func() { fmt.Printf("%#v\n", recover()) }()
		short := make([]int, 2)
		_ = [4]int(short)
	}()
}
