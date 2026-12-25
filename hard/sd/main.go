package main

import (
	"container/heap"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"iter"
	"maps"
	"os"
	"reflect"
	"regexp"
	"slices"
	"sort"
	"strings"
	"sync"
	"sync/atomic"
	"text/template"
	"time"
	"unique"
)

func try(name string, f func()) {
	defer func() {
		r := recover()
		if e, ok := r.(error); ok {
			r = e.Error()
		}
		fmt.Println(name, r)
	}()
	f()
}

type angry struct{ n int }

func (a angry) String() string               { panic("string") }
func (a angry) Error() string                { panic("error") }
func (a angry) Less(b angry) bool            { panic("less") }
func (a angry) MarshalJSON() ([]byte, error) { panic("json") }
func (a *angry) Write(p []byte) (int, error) { panic("write") }
func (a *angry) Read(p []byte) (int, error)  { panic("read") }

type pile []int

func (p pile) Len() int           { return len(p) }
func (p pile) Less(i, j int) bool { if len(p) > 3 { panic("pile") }; return p[i] < p[j] }
func (p pile) Swap(i, j int)      { p[i], p[j] = p[j], p[i] }
func (p *pile) Push(x any)        { *p = append(*p, x.(int)) }
func (p *pile) Pop() any          { panic("pop") }

func main() {
	ints := []int{5, 3, 9, 1, 7, 2, 8, 4, 6, 0, 11, 13, 12, 10, 15, 14}
	n := 0
	third := func() { n++; if n%7 == 0 { panic("third") } }
	try("sort.Slice", func() { sort.Slice(ints, func(i, j int) bool { third(); return ints[i] < ints[j] }) })
	try("sortfunc", func() { slices.SortFunc(ints, func(a, b int) int { third(); return a - b }) })
	try("stable", func() { slices.SortStableFunc(ints, func(a, b int) int { third(); return a - b }) })
	try("sort.Sort", func() { sort.Sort(pile(ints)) })
	try("binary", func() { slices.BinarySearchFunc(ints, 3, func(a, b int) int { panic("search") }) })
	sum := 0
	for _, v := range ints {
		sum += v
	}
	fmt.Println(len(ints), sum)
	try("heap", func() { p := pile{1, 2, 3}; heap.Push(&p, 1) })
	m := map[any]int{1: 1}
	try("hash", func() { m[[]int{1}] = 2 })
	try("hash get", func() { _ = m[func() {}] })
	try("hash delete", func() { delete(m, any(map[int]int{})) })
	try("equal", func() { fmt.Println(any([]int{1}) == any([]int{1})) })
	m[2] = 2
	fmt.Println(len(m))
	try("deletefunc", func() { maps.DeleteFunc(m, func(any, int) bool { panic("del") }) })
	try("range map", func() { for k := range m { delete(m, k); panic("in range") } })
	try("printf", func() { fmt.Println(fmt.Sprintf("%v %s", angry{1}, &angry{2})) })
	try("json", func() { _, err := json.Marshal(angry{}); fmt.Println(err) })
	try("write", func() { fmt.Fprintln(&angry{}, "x") })
	try("copy", func() { io.Copy(os.Stdout, &angry{}) })
	try("map strings", func() { strings.Map(func(r rune) rune { panic("rune") }, "abc") })
	try("fields", func() { strings.FieldsFunc("a b", func(r rune) bool { panic("field") }) })
	try("regexp", func() { regexp.MustCompile("a+").ReplaceAllStringFunc("caat", func(string) string { panic("re") }) })
	try("template", func() {
		t := template.Must(template.New("t").Funcs(template.FuncMap{"f": func() string { panic("tf") }}).Parse("{{f}}"))
		fmt.Println(t.Execute(io.Discard, nil) != nil)
	})
	try("reflect call", func() { reflect.ValueOf(func() { panic("refl") }).Call(nil) })
	try("reflect set", func() { reflect.ValueOf(3).SetInt(1) })
	try("makefunc", func() {
		f := reflect.MakeFunc(reflect.TypeFor[func()](), func([]reflect.Value) []reflect.Value { panic("mf") })
		f.Interface().(func())()
	})
	var once sync.Once
	try("once", func() { once.Do(func() { panic("once") }) })
	try("once again", func() { once.Do(func() { panic("never") }) })
	ov := sync.OnceValue(func() int { panic("oncevalue") })
	try("oncevalue", func() { ov() })
	try("oncevalue again", func() { ov() })
	var wg sync.WaitGroup
	try("waitgroup", func() { wg.Done() })
	pool := sync.Pool{New: func() any { panic("pool") }}
	try("pool", func() { pool.Get() })
	var sm sync.Map
	sm.Store(1, 1)
	try("syncmap", func() { sm.Range(func(k, v any) bool { panic("range") }) })
	try("syncmap key", func() { sm.Store([]int{}, 1) })
	var av atomic.Value
	av.Store(1)
	try("atomic", func() { av.Store("x") })
	try("atomic nil", func() { av.Store(nil) })
	var ch chan int
	try("close nil", func() { close(ch) })
	ch = make(chan int, 1)
	close(ch)
	try("close", func() { close(ch) })
	try("send", func() { ch <- 1 })
	try("select", func() { select { case ch <- 1: default: } })
	try("select two", func() { select { case ch <- 1: case <-time.After(time.Hour): } })
	try("make", func() { _ = make([]int, n-1000) })
	try("makechan", func() { _ = make(chan int, n-1000) })
	try("pull", func() {
		next, stop := iter.Pull(func(yield func(int) bool) { panic("pulled") })
		defer stop()
		next()
	})
	try("repeat", func() { strings.Repeat("x", n-1000) })
	try("join", func() { fmt.Println(errors.Join(angry{}).Error()) })
	try("unique", func() { unique.Make(any([]int{1})) })
	try("append", func() { ints = append(ints, func() int { panic("arg") }()) })
	try("grow", func() { slices.Grow(ints, n-1000) })
	try("timer", func() { var t time.Timer; t.Reset(1) })
	try("wait", func() { wg.Add(1); wg.Add(-2) })
	fmt.Println(len(ints), len(m), n > 0)
}
