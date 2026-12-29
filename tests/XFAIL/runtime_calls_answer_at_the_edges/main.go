package main

import (
	"fmt"
	"iter"
	"runtime"
	"runtime/debug"
	"runtime/metrics"
	"unique"
	"unsafe"
)

type label struct {
	id    int
	names [2]string
	inner struct{ tag string }
}

type small struct{ a, b int32 }

type linked struct {
	id   int
	next *linked
}

func try(name string, f func()) {
	defer func() { fmt.Println(name, recover()) }()
	f()
}

func percent() uint64 {
	s := []metrics.Sample{{Name: "/gc/gogc:percent"}}
	metrics.Read(s)
	return s[0].Value.Uint64()
}

func goroutines() {
	before := runtime.NumGoroutine()
	next, stop := iter.Pull(func(yield func(int) bool) { _ = yield(1) && yield(2) })
	fmt.Println(runtime.NumGoroutine() - before)
	next()
	fmt.Println(runtime.NumGoroutine() - before)
	next()
	next()
	fmt.Println(runtime.NumGoroutine() - before)
	stop()
	_, stop2 := iter.Pull2(func(yield func(int, int) bool) {})
	fmt.Println(runtime.NumGoroutine() - before)
	stop2()
	fmt.Println(runtime.NumGoroutine() - before)
}

func handles() {
	text := string([]byte("a long text that holds short ones"))
	short := text[2:6]
	kept := unique.Make(short).Value()
	fmt.Println(kept, unsafe.StringData(kept) == unsafe.StringData(short), unique.Make("long") == unique.Make(short))
	l := label{id: 1, names: [2]string{text[:1], text[7:11]}}
	l.inner.tag = text[12:16]
	h := unique.Make(l)
	v := h.Value()
	fmt.Println(v, v == l, unique.Make(l) == h, unique.Make(l).Value() == l)
	fmt.Println(unsafe.StringData(v.names[0]) == unsafe.StringData(l.names[0]), unsafe.StringData(v.names[1]) == unsafe.StringData(l.names[1]), unsafe.StringData(v.inner.tag) == unsafe.StringData(l.inner.tag))
	fmt.Println(unique.Make("").Value() == "", unique.Make(any("x")).Value())
}

func cleanups() {
	four := new([4]int)
	ignore := func(*int) {}
	try("the same", func() { runtime.AddCleanup(four, func(*[4]int) {}, four) })
	try("inside", func() { runtime.AddCleanup(four, ignore, &four[1]).Stop() })
	try("around", func() { runtime.AddCleanup(&four[3], ignore, &four[1]).Stop() })
	try("unsafe", func() { runtime.AddCleanup(four, func(unsafe.Pointer) {}, unsafe.Pointer(&four[2])).Stop() })
	try("elsewhere", func() { runtime.AddCleanup(four, ignore, new(int)).Stop() })
	try("nil", func() { runtime.AddCleanup(four, ignore, nil).Stop() })
	two := new([2]int64)
	try("sixteen bytes", func() { runtime.AddCleanup(two, func(*int64) {}, &two[1]).Stop() })
	tiny := new(small)
	try("eight bytes", func() { runtime.AddCleanup(tiny, func(*int32) {}, &tiny.b).Stop() })
	three := new([3]int64)
	try("twenty-four bytes", func() { runtime.AddCleanup(three, func(*int64) {}, &three[1]).Stop() })
	node := new(linked)
	try("a pointer in it", func() { runtime.AddCleanup(node, func(**linked) {}, &node.next).Stop() })
	try("a pointer beside it", func() { runtime.AddCleanup(&node.id, func(**linked) {}, &node.next).Stop() })
	runtime.KeepAlive(three)
	runtime.KeepAlive(node)
	runtime.KeepAlive(four)
	runtime.KeepAlive(two)
	runtime.KeepAlive(tiny)
}

func main() {
	var f *runtime.Func
	try("Entry", func() { _ = f.Entry() })
	try("FileLine", func() { _, _ = f.FileLine(0) })
	try("Name", func() { fmt.Printf("%q\n", f.Name()) })
	fmt.Println(percent())
	debug.SetGCPercent(0)
	fmt.Println(percent())
	debug.SetGCPercent(-5)
	fmt.Println(percent())
	debug.SetGCPercent(100)
	goroutines()
	handles()
	cleanups()
}
