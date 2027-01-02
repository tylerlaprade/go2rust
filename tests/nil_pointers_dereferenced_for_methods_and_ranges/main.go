package main

import "fmt"

type T struct {
	a int
	E
	*F
	arr [3]int
}
type E struct{ e int }
type F struct{ f int }

func (t *T) quiet() string  { return "ran" }
func (t T) value() string   { return "value" }
func (e *E) inner() string  { return "inner" }
func (e *F) far() string    { return "far" }
func (t *T) args(int) string { return "args" }

type N [4]int

func (n *N) quiet() string { return "n ran" }

type I interface{ quiet() string }

func note(i int) int { fmt.Print("note ", i, " "); return i }

func try(name string, f func()) {
	defer func() { fmt.Println(name, recover()) }()
	f()
}

func nilArr() *[4]int  { fmt.Print("called "); return nil }
func nilT() *T         { fmt.Print("called "); return nil }
func arr() [2]int      { fmt.Print("called "); return [2]int{} }

func main() {
	var t *T
	var p *[4]int
	var n *N
	var pp **T
	var i I = t
	try("call", func() { fmt.Println((*t).quiet()) })
	try("plain", func() { fmt.Println(t.quiet()) })
	try("iface", func() { fmt.Println(i.quiet()) })
	try("args", func() { fmt.Println((*t).args(note(1))) })
	try("value", func() { f := (*t).quiet; fmt.Println("made", f()) })
	try("plain value", func() { f := t.quiet; fmt.Println("made", f()) })
	try("defer", func() { defer (*t).quiet(); fmt.Print("deferred ") })
	try("defer plain", func() { defer t.quiet(); fmt.Print("deferred ") })
	try("go", func() { go (*t).quiet(); fmt.Print("went ") })
	try("inner", func() { fmt.Println((*t).inner(), t.inner()) })
	try("inner plain", func() { fmt.Println(t.inner()) })
	try("inner E", func() { fmt.Println(t.E.inner()) })
	try("far", func() { fmt.Println((&T{}).far(), (*&T{}).far()) })
	try("far nil", func() { fmt.Println((*t).far()) })
	try("paren", func() { fmt.Println((*(t)).quiet()) })
	try("double", func() { q := &t; fmt.Println((*q).quiet(), (**q).quiet()) })
	try("double nil", func() { fmt.Println((*pp).quiet()) })
	try("array type", func() { fmt.Println(n.quiet(), (*n).quiet()) })
	try("value method", func() { fmt.Println((*t).value()) })
	try("addr", func() { q := &*t; fmt.Println(q == nil) })
	try("method expr", func() { fmt.Println((*T).quiet(t), (*T).quiet(&*t)) })
	try("called", func() { fmt.Println((*nilT()).quiet()) })
	try("called args", func() { fmt.Println((*nilT()).args(note(2))) })

	try("range", func() {
		for i := range *p {
			fmt.Print(i)
		}
	})
	try("range paren", func() {
		for i := range (*p) {
			fmt.Print(i)
		}
	})
	try("range none", func() {
		for range *p {
			fmt.Print("x")
		}
	})
	try("range blank", func() {
		for i, _ := range *p {
			fmt.Print(i)
		}
	})
	try("range blanks", func() {
		for _, _ = range *p {
			fmt.Print("b")
		}
	})
	try("range values", func() {
		for i, v := range *p {
			fmt.Print(i, v)
		}
	})
	try("range pointer", func() {
		for i := range p {
			fmt.Print(i)
		}
	})
	try("range pointer values", func() {
		for i, v := range p {
			fmt.Print(i, v)
		}
	})
	try("range defined", func() {
		for i := range *n {
			fmt.Print(i)
		}
	})
	try("range field", func() {
		for i := range t.arr {
			fmt.Print(i)
		}
	})
	try("range deref field", func() {
		for i := range (*t).arr {
			fmt.Print(i)
		}
	})
	try("range call", func() {
		for i := range *nilArr() {
			fmt.Print(i)
		}
	})
	try("range call pointer", func() {
		for i := range nilArr() {
			fmt.Print(i)
		}
	})
	try("range call field", func() {
		for i := range nilT().arr {
			fmt.Print(i)
		}
	})
	try("range call array", func() {
		for i := range arr() {
			fmt.Print(i)
		}
	})
	k := 9
	var grid [3][2]int
	var ptrs []*[2]int
	try("range element", func() {
		for i := range grid[k] {
			fmt.Print(i)
		}
	})
	try("range slice element", func() {
		for i := range ptrs[k] {
			fmt.Print(i)
		}
	})
	try("range slice element deref", func() {
		for i := range *ptrs[k] {
			fmt.Print(i)
		}
	})
	try("range called element", func() {
		for i := range grid[note(k)] {
			fmt.Print(i)
		}
	})
	ch := make(chan [2]int, 1)
	ch <- [2]int{}
	try("range receive", func() {
		for i := range <-ch {
			fmt.Print(i)
		}
	})
	var m map[string]*[2]int
	try("range map", func() {
		for i := range *m["a"] {
			fmt.Print(i)
		}
	})
	var e any = 3
	try("range assert", func() {
		for i := range e.([2]int) {
			fmt.Print(i)
		}
	})
	try("range literal", func() {
		for i := range [2]int{note(1), 2} {
			fmt.Print(i)
		}
	})
	try("range func literal", func() {
		for i := range [1]func(){func() { note(1) }} {
			fmt.Print(i)
		}
	})
	try("range len", func() {
		for i := range [2]int{len(ptrs), 2} {
			fmt.Print(i)
		}
	})
	try("range conversion", func() {
		for i := range N(*p) {
			fmt.Print(i)
		}
	})

	try("len", func() { fmt.Println(len(*p), len(p), len(t.arr), cap(*p)) })
	try("len call", func() { fmt.Println(len(nilArr())) })
	try("len call deref", func() { fmt.Println(len(*nilArr())) })
	try("cap call deref", func() { fmt.Println(cap(*nilArr())) })
	try("len call field", func() { fmt.Println(len(nilT().arr)) })
	try("len element", func() { fmt.Println(len(grid[k]), len(ptrs[k])) })
	try("len called element", func() { fmt.Println(len(grid[note(k)])) })
	try("len called pointer", func() { fmt.Println(len(ptrs[note(k)])) })
	try("len blank", func() { _ = len(*nilArr()) })
}
