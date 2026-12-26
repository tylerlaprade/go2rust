package main

import (
	"errors"
	"fmt"
	"os"
	"path/filepath"
	"runtime"
	"strings"
)

type node struct {
	next *node
	val  int
}

type pair[T any] struct{ a, b T }

func trace(skip int) string {
	pcs := make([]uintptr, 32)
	frames := runtime.CallersFrames(pcs[:runtime.Callers(skip, pcs)])
	var b strings.Builder
	for {
		f, more := frames.Next()
		if strings.HasPrefix(f.Function, "main.") {
			fmt.Fprintf(&b, " %s:%d", f.Function, f.Line)
		}
		if !more {
			return b.String()
		}
	}
}

func where() {
	_, file, line, ok := runtime.Caller(1)
	fmt.Println("  at", filepath.Base(file), line, ok)
}

func try(name string, i int, f func(int)) {
	defer func() {
		if r := recover(); r != nil {
			fmt.Println(name, i, r, trace(2))
		}
	}()
	f(i)
	fmt.Println(name, i, "returned")
}

func sameCalls(i int) {
	switch i {
	case 0:
		where()
	case 1:
		where()
	case 2:
		where()
	default:
		where()
	}
}

func samePanics(i int) {
	switch i {
	case 0:
		panic("same")
	case 1:
		panic("same")
	case 2:
		panic("same")
	default:
		panic("same")
	}
}

var table = []int{1, 2, 3}

func sameIndex(i int) {
	n := i + 10
	if i == 0 {
		table[n]++
	} else if i == 1 {
		table[n]++
	} else if i == 2 {
		table[n]++
	} else {
		table[n]++
	}
}

func sameNil(i int) {
	var p *node
	if len(os.Args) > 50 {
		p = &node{}
	}
	switch i {
	case 0:
		p.val = 4
	case 1:
		p.val = 4
	case 2:
		p.val = 4
	default:
		p.val = 4
	}
}

func sameDivide(i int) {
	zero := len(os.Args) - 1
	total := 0
	switch i {
	case 0:
		total = 10 / zero
	case 1:
		total = 10 / zero
	case 2:
		total = 10 / zero
	default:
		total = 10 / zero
	}
	fmt.Println(total)
}

func sameAssert(i int) {
	var x any = i
	switch i {
	case 0:
		_ = x.(string)
	case 1:
		_ = x.(string)
	default:
		_ = x.(string)
	}
}

func twinA(i int) { table[i+7] = 1 }

func twinB(i int) { table[i+7] = 1 }

func twins(i int) {
	if i%2 == 0 {
		twinA(i)
	} else {
		twinB(i)
	}
}

func set[T any](p *pair[T], s []T, i int) {
	s[i+20] = p.a
}

func generic(i int) {
	if i%2 == 0 {
		set(&pair[int]{}, []int{1}, i)
	} else {
		set(&pair[uint]{}, []uint{1}, i)
	}
}

//go:noinline
func leaf(i int) int {
	fmt.Println("  leaf", trace(2))
	return i
}

func tail(i int) int {
	return leaf(i)
}

func tails(i int) {
	if i == 0 {
		tail(i)
	} else {
		tail(i)
	}
}

func consecutive(i int) {
	where()
	where()
	where()
}

func loops(i int) {
	for j := 0; j < 2; j++ {
		where()
	}
	for j := 0; j < 2; j++ {
		where()
	}
}

func closures(i int) {
	fs := []func(){
		func() { panic(errors.New("closure")) },
		func() { panic(errors.New("closure")) },
		func() { panic(errors.New("closure")) },
		func() { panic(errors.New("closure")) },
	}
	fs[i]()
}

func deferred(i int) {
	if i%2 == 0 {
		defer func() { where() }()
		return
	}
	defer func() { where() }()
	return
}

func spawned(i int) {
	done := make(chan string)
	body := func() { done <- trace(2) }
	if i%2 == 0 {
		go func() { body() }()
	} else {
		go func() { body() }()
	}
	fmt.Println("  goroutine", <-done)
}

func main() {
	cases := []struct {
		name string
		f    func(int)
	}{
		{"calls", sameCalls}, {"panics", samePanics}, {"index", sameIndex},
		{"nil", sameNil}, {"divide", sameDivide}, {"assert", sameAssert},
		{"twins", twins}, {"generic", generic}, {"tails", tails},
		{"consecutive", consecutive}, {"loops", loops}, {"closures", closures},
		{"deferred", deferred}, {"spawned", spawned},
	}
	for _, c := range cases {
		for i := 0; i < 4; i++ {
			try(c.name, i, c.f)
		}
	}
}
