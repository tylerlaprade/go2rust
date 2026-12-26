package main

import (
	"context"
	"errors"
	"fmt"
	"iter"
	"maps"
	"os"
	"os/exec"
	"reflect"
	"regexp"
	"runtime"
	"runtime/debug"
	"runtime/pprof"
	"slices"
	"sort"
	"strings"
	"sync"
	"time"
)

type T struct{ n int }

func (t T) value()         { show("value method") }
func (t *T) pointer(n int) { show("pointer method") }
func (T) Method(int)       { callers("reflect method") }
func (T) String() string   { callers("Stringer"); return "" }
func (T) unnamed()         { show("unnamed receiver") }

//go:noinline
func none()             { show("no arguments") }
func one(n int)         { show("one argument") }
func blank(_ int)       { show("blank argument") }
func variadic(n ...int) { show("variadic") }

//go:noinline
func generic[P any]()       { show("generic") }
func genericOne[P any](p P) { show("generic with one") }

//go:noinline
func call(f func()) { f() }

//go:noinline
func callOne[P any](f func(P), p P) { f(p) }

//go:noinline
func callTwo[P any](f func(P, int), p P) { f(p, 2) }

//go:noinline
func each[P any](p P) iter.Seq[P] { return func(yield func(P) bool) { yield(p) } }

//go:noinline
func pair[P any](p P) iter.Seq2[int, P] { return func(yield func(int, P) bool) { yield(1, p) } }

func genericClosures[P any](p P) {
	call(func() { show("no arguments, in a generic function"); fmt.Println(p) })
	callOne(func(p P) { show("one argument, in a generic function"); fmt.Println(p) }, p)
	callTwo(func(p P, _ int) { show("two arguments, in a generic function"); fmt.Println(p) }, p)
	for v := range each(p) {
		show("range body of one value, in a generic function")
		fmt.Println(v)
	}
	for _, v := range pair(p) {
		show("range body of two values, in a generic function")
		fmt.Println(v)
	}
}

type box[P any] struct{ p P }

func (b box[P]) closures() {
	callOne(func(p P) { show("one argument, in a generic type's method"); fmt.Println(p) }, b.p)
	callTwo(func(p P, _ int) { show("two arguments, in a generic type's method"); fmt.Println(p) }, b.p)
}

func empty(struct{}, [0]int) { show("empty arguments") }

//go:noinline
func results() (n int, err error) {
	show("results")
	return
}

var offsets = regexp.MustCompile(` \+0x[0-9a-f]+$`)
var arguments = regexp.MustCompile(`\((0x[0-9a-f]+|\{|\.\.\.|_).*\)$`)
var inlined = regexp.MustCompile(`(sync\.Once(Func|Values?)(\[\.\.\.\])?)\.[.0-9a-z]+(\(.*\))?`)
var numbers = regexp.MustCompile(`goroutine [0-9]+`)

func clean(text string) string {
	lines := strings.Split(text, "\n")
	for i, l := range lines {
		l = offsets.ReplaceAllString(l, "")
		if !strings.HasPrefix(l, "\t") {
			l = arguments.ReplaceAllString(l, "(...)")
		}
		if at := strings.LastIndex(l, "/"); at >= 0 && strings.HasPrefix(l, "\t") {
			l = "\t" + l[at+1:]
		}
		l = inlined.ReplaceAllString(l, "$1.closure")
		lines[i] = numbers.ReplaceAllString(l, "goroutine N")
	}
	return strings.Join(lines, "\n")
}

func show(what string) {
	fmt.Printf("== %s\n%s", what, clean(string(debug.Stack())))
}

func callers(what string) {
	pcs := make([]uintptr, 60)
	frames := runtime.CallersFrames(pcs[:runtime.Callers(2, pcs)])
	fmt.Println("==", what)
	for {
		f, more := frames.Next()
		file := f.File[strings.LastIndex(f.File, "/")+1:]
		if strings.HasSuffix(file, ".s") {
			fmt.Println(f.Function)
		} else {
			fmt.Println(inlined.ReplaceAllString(f.Function, "$1.closure"), file, f.Line)
		}
		if !more || f.Function == "main.main" {
			break
		}
	}
}

func panics() {
	defer func() {
		recover()
		show("in a deferred call")
		callers("callers in a deferred call")
	}()
	panic("recovered")
}

func again() {
	defer func() { fmt.Println("outer", recover()) }()
	defer func() {
		defer func() { recover(); show("two panics") }()
		panic("second")
	}()
	panic(fmt.Errorf("first"))
}

//go:noinline
func wait(start func(done func())) {
	done := make(chan bool)
	start(func() { close(done) })
	<-done
}

func deep(n int) {
	if n == 0 {
		show("deep")
		return
	}
	deep(n - 1)
}

type starter struct{ done func() }

func (s starter) run(n int) { show("go on a method"); s.done() }

func named(done func()) { show("go on a function"); callers("callers in a goroutine"); done() }

func caught(what string, f func()) {
	defer func() { callers(what); fmt.Println(recover()) }()
	f()
}

func ordinary() {
	T{1}.value()
	(&T{1}).pointer(3)
	T{}.unnamed()
	none()
	one(1)
	blank(1)
	variadic(1, 2)
	generic[int]()
	genericOne("a")
	genericClosures("a")
	box[int]{1}.closures()
	empty(struct{}{}, [0]int{})
	results()
	func(n int) { show("literal with one") }(1)
	panics()
	again()
	deep(60)
	deep(120)
	wait(func(done func()) { go named(done) })
	wait(func(done func()) { go starter{done}.run(1) })
	wait(func(done func()) { go func() { show("go on a literal"); done() }() })
	wait(func(done func()) { go func(n int) { go func() { show("go in a goroutine"); done() }() }(1) })
	wait(func(done func()) { time.AfterFunc(1, func() { show("a timer"); done() }) })
	var wg sync.WaitGroup
	wg.Go(func() { show("wg.Go"); callers("callers in wg.Go") })
	wg.Wait()
	wg.Go(none)
	wg.Wait()
	new(sync.Once).Do(none)
	f := none
	f()
	g := T{}.value
	g()
}

func library() {
	new(sync.Once).Do(func() { callers("once") })
	sync.OnceFunc(func() { callers("OnceFunc") })()
	sync.OnceValue(func() int { callers("OnceValue"); return 1 })()
	pool := sync.Pool{New: func() any { callers("pool"); return 1 }}
	pool.Get()
	var m sync.Map
	m.Store(1, 2)
	m.Range(func(k, v any) bool { callers("Map.Range"); return true })
	reflect.ValueOf(func(int) { callers("reflect call") }).Call([]reflect.Value{reflect.ValueOf(1)})
	reflect.ValueOf(T{}).Method(0).Call([]reflect.Value{reflect.ValueOf(1)})
	f := reflect.MakeFunc(reflect.TypeOf(func() {}), func([]reflect.Value) []reflect.Value { callers("MakeFunc"); return nil }).Interface().(func())
	f()
	sort.Slice([]int{2, 1}, func(i, j int) bool { callers("sort.Slice"); return false })
	slices.SortFunc([]int{2, 1}, func(a, b int) int { callers("slices.SortFunc"); return 0 })
	next, stop := iter.Pull(func(yield func(int) bool) { callers("iter.Pull"); show("a coroutine"); yield(1) })
	next()
	stop()
	next2, stop2 := iter.Pull2(func(yield func(int, string) bool) {
		show("a coroutine of pairs")
		inner, stop := iter.Pull(func(yield func(int) bool) { show("a coroutine of a coroutine"); yield(1) })
		inner()
		stop()
		yield(1, "")
	})
	next2()
	stop2()
	_ = fmt.Sprint(T{})
	strings.Map(func(r rune) rune { callers("strings.Map"); return r }, "a")
	strings.FieldsFunc("a", func(r rune) bool { callers("FieldsFunc"); return false })
	pprof.Do(context.Background(), pprof.Labels("a", "b"), func(context.Context) { callers("pprof.Do") })
	done := make(chan bool)
	time.AfterFunc(1, func() { callers("AfterFunc"); done <- true })
	<-done
	ctx, cancel := context.WithCancel(context.Background())
	context.AfterFunc(ctx, func() { callers("context.AfterFunc"); done <- true })
	cancel()
	<-done
	for range maps.Keys(map[int]int{1: 1}) {
		callers("range over maps.Keys")
	}
}

func once() {
	f := sync.OnceFunc(func() { panic("func") })
	caught("OnceFunc panics", f)
	caught("OnceFunc again", f)
	v := sync.OnceValue(func() int { panic("value") })
	caught("OnceValue panics", func() { v() })
	caught("OnceValue again", func() { v() })
	vs := sync.OnceValues(func() (int, int) { panic("values") })
	caught("OnceValues panics", func() { vs() })
	caught("OnceValues again", func() { vs() })
	sync.OnceValues(func() (int, int) { callers("OnceValues"); return 1, 2 })()
	caught("Once panics", func() { new(sync.Once).Do(func() { panic("once") }) })
}

func crash(how string) {
	switch how {
	case "goroutine":
		go func() { panics(); one2(3) }()
		time.Sleep(time.Minute)
	case "group":
		var wg sync.WaitGroup
		wg.Go(func() { panic("in a group") })
		wg.Wait()
	case "once":
		sync.OnceFunc(func() { panic(errors.New("once")) })()
	case "goexit":
		go func() {
			defer func() { callers("Goexit") }()
			sync.OnceFunc(runtime.Goexit)()
		}()
		time.Sleep(time.Minute)
	case "main":
		one2(2)
	}
}

func crashes() {
	for _, how := range []string{"main", "goroutine", "group", "once", "goexit"} {
		var stderr strings.Builder
		child := exec.Command(os.Args[0], how)
		child.Stderr = &stderr
		err := child.Run()
		fmt.Printf("== crash: %s, %v\n%s", how, err, clean(stderr.String()))
	}
}

func one2(n int) { panic(n) }

func main() {
	if len(os.Args) > 1 {
		crash(os.Args[1])
		return
	}
	ordinary()
	library()
	once()
	crashes()
}
