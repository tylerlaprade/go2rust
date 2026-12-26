package main

import (
	"fmt"
	"reflect"
	"runtime"
	"sync"
	"sync/atomic"
	"unique"
	"unsafe"
)

type mine sync.Mutex
type again mine
type rw sync.RWMutex
type wg sync.WaitGroup
type once sync.Once
type pool sync.Pool
type smap sync.Map
type cond sync.Cond
type locker sync.Locker

type count atomic.Int64
type c32 atomic.Int32
type u32 atomic.Uint32
type u64 atomic.Uint64
type uptr atomic.Uintptr
type flag atomic.Bool
type val atomic.Value
type intPtr atomic.Pointer[int]
type ptrTo[T any] atomic.Pointer[T]
type pairPtr[K comparable, V any] atomic.Pointer[map[K]V]
type handle unique.Handle[string]
type handleOf[T comparable] unique.Handle[T]

type stats runtime.MemStats
type frame runtime.Frame
type frames runtime.Frames
type fn runtime.Func
type record runtime.StackRecord
type block runtime.BlockProfileRecord
type memrec runtime.MemProfileRecord
type nilErr runtime.PanicNilError
type taErr runtime.TypeAssertionError
type pinner runtime.Pinner
type cleanup runtime.Cleanup
type rterr runtime.Error

func (m *mine) Lock()          { (*sync.Mutex)(m).Lock() }
func (m *mine) Unlock()        { (*sync.Mutex)(m).Unlock() }
func (c *count) Up() int64     { return (*atomic.Int64)(c).Add(1) }
func (p *ptrTo[T]) Get() (t T) { return *(*atomic.Pointer[T])(p).Load() }

type guarded struct {
	mine
	n     int
	total count
	sets  [2]again
}

func get(s stats) uint64 { return s.Alloc }

func newFrame() frame { return frame{File: "f.go", Line: 3} }

func newBlock() block {
	return block{Count: 2, StackRecord: runtime.StackRecord{Stack0: [32]uintptr{7, 8}}}
}

func try(f func()) {
	defer func() {
		if r := recover(); r != nil {
			fmt.Println("panic:", r)
		}
	}()
	f()
}

func main() {
	m := new(mine)
	(*sync.Mutex)(m).Lock()
	fmt.Println((*sync.Mutex)(m).TryLock(), *m == mine{}, mine(sync.Mutex{}) == mine{})
	m.Unlock()
	fmt.Println(*m == mine{}, sync.Mutex(*m) == sync.Mutex{}, again(*m) == again{})
	a := (*again)(m)
	(*mine)(a).Lock()
	fmt.Println((*sync.Mutex)(a).TryLock())

	var g guarded
	var w wg
	for range 8 {
		(*sync.WaitGroup)(&w).Go(func() {
			for range 100 {
				g.Lock()
				g.n++
				g.Unlock()
				g.total.Up()
				(*sync.Mutex)(&g.sets[1]).Lock()
				(*sync.Mutex)(&g.sets[1]).Unlock()
			}
		})
	}
	(*sync.WaitGroup)(&w).Wait()
	fmt.Println(g.n, (*atomic.Int64)(&g.total).Load(), unsafe.Sizeof(g.mine))

	var l sync.Locker = &g.mine
	l.Lock()
	var ll locker = l
	ll.Unlock()
	fmt.Println((*sync.RWMutex)(new(rw)).TryRLock())

	var o once
	for range 3 {
		(*sync.Once)(&o).Do(func() { fmt.Println("once") })
	}
	p := &pool{New: func() any { return "new" }}
	fmt.Println((*sync.Pool)(p).Get(), p.New(), pool{}.New == nil)
	p.New = func() any { return "newer" }
	fmt.Println((*sync.Pool)(p).Get(), sync.Pool(*p).New())
	var s smap
	(*sync.Map)(&s).Store(1, "one")
	fmt.Println((*sync.Map)(&s).Load(1))
	c := cond{L: new(sync.Mutex)}
	c.L.Lock()
	(*sync.Cond)(&c).Signal()
	c.L.Unlock()

	var (
		i   c32
		u   u32
		uu  u64
		up  uptr
		b   flag
		v   val
		ip  intPtr
		sp  ptrTo[string]
		mp  pairPtr[string, int]
		num = 5
		str = "s"
	)
	(*atomic.Int32)(&i).Store(-4)
	(*atomic.Uint32)(&u).Store(4)
	(*atomic.Uint64)(&uu).Store(1 << 40)
	(*atomic.Uintptr)(&up).Store(9)
	(*atomic.Bool)(&b).Store(true)
	(*atomic.Value)(&v).Store("v")
	(*atomic.Pointer[int])(&ip).Store(&num)
	(*atomic.Pointer[string])(&sp).Store(&str)
	(*atomic.Pointer[map[string]int])(&mp).Store(&map[string]int{"a": 1})
	fmt.Println((*atomic.Int32)(&i).Load(), (*atomic.Uint32)(&u).Load(), (*atomic.Uint64)(&uu).Load(), (*atomic.Uintptr)(&up).Load(),
		(*atomic.Bool)(&b).Load(), (*atomic.Value)(&v).Load(), *(*atomic.Pointer[int])(&ip).Load(), sp.Get(), *(*atomic.Pointer[map[string]int])(&mp).Load())

	h, k := handle(unique.Make("x")), handleOf[int](unique.Make(3))
	fmt.Println(h == handle(unique.Make("x")), unique.Handle[string](h).Value(), unique.Handle[int](k).Value())

	var ms stats
	runtime.ReadMemStats((*runtime.MemStats)(&ms))
	fmt.Println(ms.Alloc > 0, get(ms) == ms.Alloc, len(ms.PauseNs), len(ms.BySize))
	ms.Alloc = 7
	ms.PauseNs[3] = 4
	pa := &ms.Alloc
	*pa++
	fmt.Println(ms.Alloc, ms.PauseNs[3], runtime.MemStats(ms).Alloc)

	f := newFrame()
	f.Line++
	fmt.Println(f.File, f.Line, newFrame().Line, runtime.Frame(f).Line, frame{Function: "x"} == frame{Function: "x"})
	pcs := make([]uintptr, 1)
	runtime.Callers(1, pcs)
	fs := (*frames)(runtime.CallersFrames(pcs))
	fr, more := (*runtime.Frames)(fs).Next()
	fmt.Println(fr.Function, more, (*runtime.Func)((*fn)(runtime.FuncForPC(reflect.ValueOf(newFrame).Pointer()))).Name())

	r := record{Stack0: [32]uintptr{1, 2}}
	r.Stack0[2] = 3
	fmt.Println((*runtime.StackRecord)(&r).Stack())
	bl := newBlock()
	bl.Stack0[1]++
	bl.Cycles = 6
	fmt.Println(bl.Stack(), bl.Count, bl.Cycles, bl.StackRecord.Stack0[0], newBlock().Stack0[1])
	var st interface{ Stack() []uintptr } = &bl
	fmt.Println(st.Stack(), bl.Stack())
	mr := memrec{AllocBytes: 9, FreeBytes: 4}
	fmt.Println((*runtime.MemProfileRecord)(&mr).InUseBytes(), mr.AllocBytes)
	fmt.Println((*runtime.PanicNilError)(&nilErr{}).Error(), taErr{} == taErr{})
	var pin pinner
	(*runtime.Pinner)(&pin).Pin(&num)
	(*runtime.Pinner)(&pin).Unpin()
	runtime.Cleanup(cleanup{}).Stop()
	try(func() {
		defer func() { fmt.Println(rterr(recover().(runtime.Error)).Error()) }()
		var np *stats
		fmt.Println(np.Alloc)
	})
	try(func() { var np *guarded; np.Lock() })

	type plain struct{ Stack0 [32]uintptr }
	pl := plain(r)
	fmt.Println(pl.Stack0[1], record(pl).Stack0[2], (*record)(&pl).Stack0[0], struct{ Stack0 [32]uintptr }(r).Stack0[0])

	for _, x := range []any{mine{}, again{}, &g.mine, count{}, sp, &sp, mp, h, k, ms, r, &bl, pin} {
		t := reflect.TypeOf(x)
		_, isLocker := x.(sync.Locker)
		_, isMutex := x.(sync.Mutex)
		fmt.Printf("%T %v %v %v %v %v %v\n", x, t.Name(), t.Kind(), t.Size(), t.NumMethod(), isLocker, isMutex)
	}
	arr := map[mine]int{{}: 1}
	arr[mine{}]++
	ch := make(chan again, 1)
	ch <- again{}
	fmt.Println(arr[*new(mine)], <-ch == again{}, []mine{{}, {}}[1] == mine{})
}
