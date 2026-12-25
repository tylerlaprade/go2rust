package main

import (
	"fmt"
	"os"
	"runtime"
)

type pair struct{ a, b *pair }

//go:noinline
func where(s string) {
	_, _, line, _ := runtime.Caller(1)
	fmt.Println(s, line)
}

//go:noinline
func index(xs, ys []int, k string, i int) int {
	if k == "a" {
		return xs[i]
	}
	if k == "b" {
		return ys[i]
	}
	return xs[i+1]
}

//go:noinline
func throw(k string) {
	switch k {
	case "a":
		panic("same")
	case "b":
		panic("same")
	case "c":
		panic(fmt.Sprint("other", k))
	}
}

//go:noinline
func null(p *pair, k string) *pair {
	if k == "a" {
		return p.a.a
	}
	if k == "b" {
		return p.b.b
	}
	return p.a.b
}

//go:noinline
func divide(k string, x, y int) int {
	if k == "a" {
		return x / y
	}
	if k == "b" {
		return y / (y + 0*x)
	}
	return x % y
}

//go:noinline
func write(m, n map[string]int, k string) {
	if k == "a" {
		m[k] = 1
	} else if k == "b" {
		n[k] = 1
	} else {
		m["c"] = 2
	}
}

//go:noinline
func convert(v any, k string) int {
	if k == "a" {
		return v.(int)
	}
	if k == "b" {
		return v.(int) + 1
	}
	return v.(int) * 2
}

//go:noinline
func call(k string) {
	if k == "a" {
		where("call")
	} else if k == "b" {
		where("call")
	} else {
		where("call")
	}
}

//go:noinline
func slice(xs []int, k string, i int) []int {
	if k == "a" {
		return xs[i:]
	}
	if k == "b" {
		return xs[:i]
	}
	return xs[1:i]
}

func try(name, k string, f func()) {
	defer func() {
		r := recover()
		if r == nil {
			return
		}
		pcs := make([]uintptr, 20)
		frames := runtime.CallersFrames(pcs[:runtime.Callers(1, pcs)])
		for {
			f, more := frames.Next()
			if len(f.Function) > 5 && f.Function[:5] == "main." && f.Function != "main.try.func1" {
				fmt.Println(name, k, f.Function, f.Line)
				return
			}
			if !more {
				return
			}
		}
	}()
	f()
}

func main() {
	n := len(os.Args)
	others(n)
	tails(n)
	for _, k := range []string{"a", "b", "c"} {
		try("index", k, func() { index([]int{1}, []int{2}, k, 4+n) })
		try("throw", k, func() { throw(k) })
		try("null", k, func() { null(&pair{}, k) })
		try("divide", k, func() { divide(k, 5, n-1) })
		try("write", k, func() { write(nil, nil, k) })
		try("convert", k, func() { convert("s", k) })
		try("slice", k, func() { slice(nil, k, 5+n) })
		call(k)
	}
}
