package main

import (
	"fmt"
	"runtime/debug"
	"unsafe"
)

type pair struct{ a, b int }

type nested struct {
	inner struct{ list [3]pair }
	next  *pair
}

var whole = &pair{1, 2}

var _ = whole.b

type embedded struct{ *pair }

type large struct {
	first   int
	list    [1 << 20]int
	nothing struct{}
	last    int
}

func index(i int) func() int {
	return func() int { fmt.Println("index", i); return i }
}

func at(address uintptr) unsafe.Pointer { return *(*unsafe.Pointer)(unsafe.Pointer(&address)) }

func value(p *int)                        { _ = *p }
func inParentheses(p *int)                { _ = (*(p)) }
func structure(p *pair)                   { _ = *p }
func field(p *pair)                       { _ = p.b }
func fieldOfValue(p *pair)                { _ = (*p).b }
func element(p *[4]int, i int)            { _ = p[i] }
func elementOfValue(p *[4]int, i int)     { _ = (*p)[i] }
func deep(p *nested, i int)               { _ = p.inner.list[i].b }
func behindAField(p *nested)              { _ = p.next.a }
func behindAnEmbeddedPointer(e embedded)  { _ = e.b }
func behindTwoStructs(p *embedded)        { _ = p.b }
func declared(p *int)                     { var _ = *p }
func declaredWithAnother(p *pair) int     { var a, _ = 1, p.b; return a }
func definedWithAnother(p *pair) int      { a, _ := 1, p.b; return a }
func assignedWithAnother(p *pair) (a int) { a, _ = 1, p.b; return a }
func ofAnyType[T any](p *T)               { _ = *p }
func farField(p *large)                   { _ = p.last }
func farElement(p *large, i int)          { _ = p.list[i] }
func ofNoSize(p *large)                   { _ = p.nothing }
func behindAPointer(p **int)              { _ = **p }
func inTwoArrays(p *[4][4]int, i, j int)  { _ = p[i][j] }
func called(p *[4]int, i func() int)      { _ = p[i()] }
func bothCalled(p, i func() int, a *[4]int) {
	_ = func() *[4]int { p(); return a }()[i()]
}
func changedByACall(p *[4]int) { _ = p[func() int { p = nil; return 1 }()] }

func try(name string, f func()) {
	defer func() {
		err := recover()
		if at, ok := err.(interface{ Addr() uintptr }); ok {
			fmt.Printf("%s: %v at %#x\n", name, err, at.Addr())
			return
		}
		fmt.Printf("%s: %v\n", name, err)
	}()
	f()
}

func main() {
	debug.SetGCPercent(-1)
	debug.SetPanicOnFault(true)
	good := nested{next: &pair{}}
	for _, address := range []uintptr{uintptr(unsafe.Pointer(&good)), 0, 8, 0x5000} {
		p := at(address)
		if p != unsafe.Pointer(&good) {
			fmt.Printf("%#x\n", address)
		}
		started := uintptr(unsafe.Pointer(&good))
		try("value", func() { value((*int)(p)) })
		try("in parentheses", func() { inParentheses((*int)(p)) })
		try("struct", func() { structure((*pair)(p)) })
		try("field", func() { field((*pair)(p)) })
		try("field of a value", func() { fieldOfValue((*pair)(p)) })
		try("element", func() { element((*[4]int)(p), 1) })
		try("element out of range", func() { element(&[4]int{}, 4) })
		try("element of a value", func() { elementOfValue((*[4]int)(p), 1) })
		try("deep", func() { deep((*nested)(p), 2) })
		if p == unsafe.Pointer(&good) {
			try("behind a field", func() { behindAField(&good) })
		} else {
			try("behind a field", func() { behindAField(&nested{next: (*pair)(p)}) })
		}
		try("behind an embedded pointer", func() { behindAnEmbeddedPointer(embedded{(*pair)(p)}) })
		try("behind two structs", func() { behindTwoStructs(&embedded{(*pair)(p)}) })
		try("behind two structs, the first bad", func() { behindTwoStructs((*embedded)(p)) })
		try("both called", func() { bothCalled(index(7), index(2), (*[4]int)(p)) })
		try("both called and out of range", func() { bothCalled(index(7), index(4), (*[4]int)(p)) })
		try("changed by a call", func() { changedByACall((*[4]int)(p)) })
		try("declared", func() { declared((*int)(p)) })
		try("declared with another", func() { declaredWithAnother((*pair)(p)) })
		try("defined with another", func() { definedWithAnother((*pair)(p)) })
		try("assigned with another", func() { assignedWithAnother((*pair)(p)) })
		try("of any type", func() { ofAnyType((*[2]string)(p)) })
		try("far field", func() { farField((*large)(p)) })
		try("far element", func() { farElement((*large)(p), 1<<19) })
		try("far element out of range", func() { farElement((*large)(p), 1<<20) })
		try("field of no size", func() { ofNoSize((*large)(p)) })
		try("in two arrays", func() { inTwoArrays((*[4][4]int)(p), 1, 2) })
		try("in two arrays, out of range", func() { inTwoArrays((*[4][4]int)(p), 4, 5) })
		try("out of range", func() { element((*[4]int)(p), 4) })
		try("called", func() { called((*[4]int)(p), index(2)) })
		try("called and out of range", func() { called((*[4]int)(p), index(4)) })
		if address != 0 && address != 8 && address != 0x5000 {
			fmt.Println("MOVED", started != uintptr(unsafe.Pointer(&good)), "STALE", p != unsafe.Pointer(&good))
		}
		if p != unsafe.Pointer(&good) {
			try("behind a pointer", func() { behindAPointer((**int)(p)) })
			try("behind two pointers", func() { q := (*int)(p); behindAPointer(&q) })
		}
	}
	nothing := &struct{}{}
	try("of no size", func() { _ = *nothing })
	nothing = nil
	try("of no size and nil", func() { _ = *nothing })
}
