package main

import (
	"fmt"

	"deferred_literals_named_as_go_names_them/other"
)

type Ledger struct{ name string }

type Table[K comparable, V any] struct{ rows map[K]V }

type Words []string

func Guard(name string, f func()) {
	defer func() {
		fmt.Println(name, "main:", recover())
	}()
	f()
}

func below() any { return recover() }

func nested(name string) (seen any) {
	defer func() {
		seen = recover()
	}()
	defer func() {
		fmt.Println(name, "a function it calls sees", below(), other.Below())
		func() {
			fmt.Println(name, "a literal it calls sees", recover())
		}()
	}()
	panic(name)
}

func (l *Ledger) Post(amount int) (err error) {
	defer func() {
		if r := recover(); r != nil {
			err = fmt.Errorf("%s: %v", l.name, r)
		}
	}()
	defer func() {
		defer func() {
			fmt.Println("inner", recover())
			panic("from inner")
		}()
		if amount < 0 {
			panic("negative")
		}
	}()
	return nil
}

func (l Ledger) func1() (r any) {
	defer func() { r = recover() }()
	defer l.show()
	panic("in func1")
}

func (l Ledger) show() {
	defer func() { fmt.Println("show", recover()) }()
	fmt.Println("showing", l.name)
}

func (t *Table[K, V]) Row(k K) (v V, problem any) {
	defer func() { problem = recover() }()
	if _, ok := t.rows[k]; !ok {
		panic(fmt.Sprint("no row ", k))
	}
	return t.rows[k], nil
}

func first[T any](items []T) (item T, problem any) {
	defer func() { problem = recover() }()
	return items[0], nil
}

func (w Words) All(yield func(int, string) bool) {
	defer func() { fmt.Println("done ranging", recover()) }()
	for i, s := range w {
		if !yield(i, s) {
			return
		}
	}
}

func ranged(w Words) (problem any) {
	defer func() { problem = recover() }()
	for i, s := range w.All {
		defer func() { fmt.Println("leaving", i, recover()) }()
		for range w.All {
			defer func() { fmt.Println("leaving inside", s, recover()) }()
			break
		}
		if s == "stop" {
			panic("stopped")
		}
	}
	return nil
}

func argument(run func(func())) {
	defer run(func() {
		defer func() { fmt.Println("argument", recover()) }()
		panic("in an argument")
	})
	defer func(f func()) {
		defer func() { fmt.Println("parameter", recover()) }()
		f()
	}(func() { panic("in a parameter") })
}

var safely = func(f func()) (problem any) {
	defer func() { problem = recover() }()
	f()
	return nil
}

var table = map[string]func() any{
	"one": func() (r any) {
		defer func() { r = recover() }()
		panic("one")
	},
	"two": func() (r any) {
		defer func() { r = recover() }()
		panic("two")
	},
}

func init() {
	defer func() { fmt.Println("first init", recover()) }()
	panic("a")
}

func init() {
	defer func() { fmt.Println("second init", recover()) }()
	panic("b")
}

func main() {
	Guard("one", func() { panic(1) })
	other.Guard("two", func() { panic(2) })
	other.Guard("three", func() { Guard("four", func() { panic(4) }) })
	fmt.Println(nested("nested"))
	l := &Ledger{"cash"}
	fmt.Println(l.Post(5))
	fmt.Println(l.Post(-5))
	fmt.Println(l.func1())
	t := &Table[string, int]{map[string]int{"a": 1}}
	fmt.Println(t.Row("a"))
	fmt.Println(t.Row("b"))
	fmt.Println(first([]int{7}))
	fmt.Println(first([]string{}))
	fmt.Println(ranged(Words{"go", "stop", "never"}))
	argument(func(f func()) { f() })
	fmt.Println(safely(func() { panic("unsafe") }), safely(func() {}))
	fmt.Println(table["one"](), table["two"]())
	done := make(chan any)
	go func() {
		defer func() { done <- recover() }()
		panic("on its own")
	}()
	fmt.Println(<-done)
}
