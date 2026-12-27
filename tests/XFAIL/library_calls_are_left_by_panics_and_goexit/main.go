package main

import (
	"context"
	"encoding/json"
	"fmt"
	"io"
	"iter"
	"maps"
	"os"
	"reflect"
	"regexp"
	"runtime"
	"slices"
	"sort"
	"strings"
	"sync"
	"sync/atomic"
	"text/template"
	"time"
)

var kept atomic.Int64

type loud struct{ f func() }

func (l loud) String() string               { l.f(); return "said" }
func (l loud) MarshalJSON() ([]byte, error) { l.f(); return []byte(`"said"`), nil }
func (l loud) Error() string                { l.f(); return "said" }
func (l loud) Write(p []byte) (int, error)  { l.f(); return len(p), nil }
func (l loud) Read(p []byte) (int, error)   { l.f(); return 0, io.EOF }
func (l loud) Say() string                  { l.f(); return "said" }

type list []int

func (l list) Len() int { return len(l) }

type byCall struct {
	list
	f func()
}

func (b byCall) Less(i, j int) bool { b.f(); return b.list[i] < b.list[j] }
func (b byCall) Swap(i, j int)      { b.list[i], b.list[j] = b.list[j], b.list[i] }

var (
	once   sync.Once
	pool   = sync.Pool{}
	table  sync.Map
	mu     sync.Mutex
	rw     sync.RWMutex
	shared = map[int]string{1: "a", 2: "b", 3: "c"}
	pages  = template.Must(template.New("t").Funcs(template.FuncMap{"no": func() string { return "" }}).Parse("{{.Say}}"))
	word   = regexp.MustCompile(`\w+`)
)

var places = []struct {
	name  string
	run   func(f func())
	after func() string
}{
	{"straight", func(f func()) { f() }, nil},
	{"once", func(f func()) { once = sync.Once{}; once.Do(f) }, func() string { s := "not again"; once.Do(func() { s = "again" }); return s }},
	{"once func", func(f func()) { g := sync.OnceFunc(f); defer g(); g() }, nil},
	{"once value", func(f func()) {
		g := sync.OnceValue(func() int { f(); return 3 })
		defer func() { fmt.Sprint(g()) }()
		g()
	}, nil},
	{"pool", func(f func()) { p := sync.Pool{New: func() any { f(); return 1 }}; p.Get() }, func() string { pool.Put(3); return fmt.Sprint(pool.Get() != nil) }},
	{"sync map", func(f func()) { table.Store(1, 2); table.Range(func(k, v any) bool { f(); return true }) }, func() string { table.Store(5, 6); v, _ := table.Load(5); return fmt.Sprint(v) }},
	{"map range", func(f func()) {
		for range shared {
			f()
		}
	}, func() string { shared[4] = "d"; delete(shared, 4); return fmt.Sprint(len(shared)) }},
	{"map key", func(f func()) { m := map[any]int{}; m[loud{f}]++ }, func() string { m := map[any]int{1: 2}; return fmt.Sprint(m[1]) }},
	{"map iterator", func(f func()) {
		for range maps.Keys(shared) {
			f()
		}
	}, nil},
	{"sort", func(f func()) { sort.Sort(byCall{list{3, 1, 2}, f}) }, nil},
	{"sort slice", func(f func()) { s := []int{3, 1, 2}; sort.Slice(s, func(i, j int) bool { f(); return s[i] < s[j] }) }, nil},
	{"slices sort", func(f func()) { slices.SortFunc([]int{3, 1, 2}, func(a, b int) int { f(); return a - b }) }, nil},
	{"strings map", func(f func()) { strings.Map(func(r rune) rune { f(); return r }, "abc") }, nil},
	{"regexp", func(f func()) { word.ReplaceAllStringFunc("a b", func(s string) string { f(); return s }) }, func() string { return word.ReplaceAllString("a b", "x") }},
	{"print", func(f func()) { fmt.Sprint(loud{f}) }, func() string { return fmt.Sprint(loud{func() {}}) }},
	{"print error", func(f func()) { fmt.Sprintf("%v %d", error(loud{f}), 4) }, func() string { return fmt.Sprintf("%v", 5) }},
	{"print to", func(f func()) { fmt.Fprintf(loud{f}, "%d", 4) }, nil},
	{"json", func(f func()) { json.Marshal(map[string]any{"a": loud{f}}) }, func() string { b, err := json.Marshal(loud{func() {}}); return fmt.Sprint(string(b), err) }},
	{"read all", func(f func()) { io.ReadAll(loud{f}) }, nil},
	{"template", func(f func()) { pages.Execute(io.Discard, loud{f}) }, func() string { var b strings.Builder; pages.Execute(&b, loud{func() {}}); return b.String() }},
	{"reflect call", func(f func()) { reflect.ValueOf(f).Call(nil) }, nil},
	{"reflect method", func(f func()) { reflect.ValueOf(loud{f}).MethodByName("Say").Call(nil) }, nil},
	{"made func", func(f func()) {
		g := reflect.MakeFunc(reflect.TypeOf(f), func([]reflect.Value) []reflect.Value { f(); return nil })
		g.Interface().(func())()
	}, nil},
	{"mutex", func(f func()) { mu.Lock(); defer mu.Unlock(); f() }, func() string { mu.Lock(); mu.Unlock(); return "locks" }},
	{"read lock", func(f func()) { rw.RLock(); defer rw.RUnlock(); f() }, func() string { rw.Lock(); rw.Unlock(); return "locks" }},
	{"cond", func(f func()) { c := sync.NewCond(&mu); c.L.Lock(); defer c.L.Unlock(); c.Signal(); f() }, nil},
	{"pull", func(f func()) {
		next, stop := iter.Pull(func(yield func(int) bool) { yield(1); f(); yield(2) })
		defer stop()
		next()
		next()
	}, nil},
	{"pull stop", func(f func()) {
		next, stop := iter.Pull(func(yield func(int) bool) { defer f(); yield(1) })
		next()
		stop()
	}, nil},
	{"range func", func(f func()) {
		for i := range func(yield func(int) bool) { defer yield2(yield); yield(1) } {
			defer f()
			if i == 2 {
				break
			}
		}
	}, nil},
	{"select", func(f func()) {
		c := make(chan int, 1)
		select {
		case c <- func() int { f(); return 1 }():
		default:
		}
	}, nil},
	{"append", func(f func()) { s := append([]string{"a"}, loud{f}.Say(), "b"); kept.Store(int64(len(s))) }, nil},
	{"context", func(f func()) {
		ctx, cancel := context.WithCancelCause(context.Background())
		defer cancel(nil)
		cancel(loud{func() {}})
		fmt.Sprint(ctx, context.Cause(ctx))
		f()
	}, nil},
	{"wait group", func(f func()) { var w sync.WaitGroup; w.Go(func() { defer named(new(string)); f() }); w.Wait() }, nil},
	{"deep", func(f func()) { deep(3000, f) }, nil},
	{"many defers", func(f func()) {
		for i := range 50 {
			defer func() { kept.Add(int64(i)) }()
		}
		f()
	}, nil},
}

func yield2(yield func(int) bool) { recover() }

func deep(n int, f func()) {
	var pad [20]int
	pad[n%20] = n
	if n%100 == 0 {
		defer kept.Add(int64(pad[3]))
	}
	if n == 0 {
		f()
		return
	}
	deep(n-1, f)
	kept.Add(int64(pad[n%20]))
}

func named(s *string) {
	if r := recover(); r != nil {
		*s += fmt.Sprint(" recovered ", r)
	}
}

type ways struct {
	name string
	f    func()
}

var how = []ways{
	{"goexit", runtime.Goexit},
	{"panic", func() { panic("plain") }},
	{"goexit in a panic", func() { defer runtime.Goexit(); panic("lost") }},
	{"panic in a goexit", func() { defer func() { defer named(new(string)); panic("inner") }(); runtime.Goexit() }},
	{"goexit twice", func() { defer runtime.Goexit(); defer runtime.Goexit(); runtime.Goexit() }},
}

func try(run func(func()), after func() string, f func()) string {
	var s string
	done := make(chan bool)
	go func() {
		defer close(done)
		defer named(&s)
		run(f)
		s += " returned"
	}()
	select {
	case <-done:
	case <-time.After(20 * time.Second):
		return " STUCK"
	}
	if after != nil {
		c := make(chan string, 1)
		go func() { c <- after() }()
		select {
		case a := <-c:
			s += " then " + a
		case <-time.After(20 * time.Second):
			s += " then STUCK"
		}
	}
	return s
}

func resident() int {
	var m runtime.MemStats
	runtime.GC()
	runtime.ReadMemStats(&m)
	return int(m.HeapAlloc >> 20)
}

func main() {
	for _, p := range places {
		for _, h := range how {
			fmt.Printf("%s, %s:%s\n", p.name, h.name, try(p.run, p.after, h.f))
		}
	}
	timer := make(chan bool, 1)
	time.AfterFunc(time.Millisecond, func() { defer func() { timer <- true }(); runtime.Goexit() })
	<-timer
	time.AfterFunc(time.Millisecond, func() { timer <- true })
	<-timer
	fmt.Println("timers go on")
	ctx, cancel := context.WithCancel(context.Background())
	context.AfterFunc(ctx, func() { defer func() { timer <- true }(); runtime.Goexit() })
	cancel()
	<-timer
	var differed atomic.Int64
	var first []string
	quick := func(each func(string)) {
		for _, p := range places {
			if p.name == "once" || p.name == "deep" || strings.HasPrefix(p.name, "map") || p.name == "sync map" {
				continue
			}
			for _, h := range how {
				each(try(p.run, nil, h.f))
			}
		}
	}
	quick(func(s string) { first = append(first, s) })
	var stop atomic.Bool
	collected := make(chan bool)
	go func() {
		for !stop.Load() {
			runtime.GC()
		}
		close(collected)
	}()
	var w sync.WaitGroup
	for range 4 {
		w.Go(func() {
			for range 30 {
				i := 0
				quick(func(s string) {
					if s != first[i] {
						differed.Add(1)
					}
					i++
				})
			}
		})
	}
	w.Wait()
	stop.Store(true)
	<-collected
	fmt.Println("differed", differed.Load())
	before := resident()
	for range 100000 {
		done := make(chan bool)
		go func() {
			defer close(done)
			defer named(new(string))
			buffer := make([]byte, 2000)
			kept.Store(int64(buffer[7]))
			fmt.Sprint(loud{runtime.Goexit}, buffer[:3])
		}()
		<-done
		func() {
			defer named(new(string))
			buffer := make([]byte, 2000)
			fmt.Sprint(buffer[:3], []any{loud{func() {}}})
		}()
	}
	if grown := resident() - before; grown > 30 {
		fmt.Println("grew by", grown, "MB")
	}
	if len(os.Args) > 1 {
		defer fmt.Println("main's deferred call")
		go func() { time.Sleep(50 * time.Millisecond); os.Exit(7) }()
		runtime.Goexit()
	}
}
