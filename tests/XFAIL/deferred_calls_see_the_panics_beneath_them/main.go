package main

import (
	"errors"
	"fmt"
	"runtime"
	"strings"
)

func frames(name string) {
	pcs := make([]uintptr, 200)
	list := runtime.CallersFrames(pcs[:runtime.Callers(2, pcs)])
	var out []string
	for {
		f, more := list.Next()
		if strings.HasPrefix(f.Function, "main.") && f.Function != "main.main" && !strings.HasPrefix(f.Function, "main.main.") {
			out = append(out, fmt.Sprintf("%s:%d", f.Function[5:], f.Line))
		}
		if !more {
			break
		}
	}
	fmt.Println(name, len(out), strings.Join(out, " "))
}

func three() {
	defer func() { fmt.Println("three", recover()) }()
	defer func() {
		defer func() {
			defer frames("third")
			panic("c")
		}()
		defer frames("second")
		panic("b")
	}()
	defer frames("first")
	panic("a")
}

func recoverInside() {
	defer frames("after")
	defer func() {
		func() {
			defer func() { recover(); frames("inner recovered") }()
			panic("inner")
		}()
		frames("inner done")
		fmt.Println(recover())
		frames("outer recovered")
	}()
	var m map[string]int
	m["x"] = 1
}

func replaced() (err error) {
	defer func() {
		frames("replaced")
		err = fmt.Errorf("%v", recover())
	}()
	defer func() {
		var p *struct{ n int }
		p.n++
	}()
	panic("first")
}

type walker struct{ depth int }

func (w *walker) walk() {
	defer w.leave()
	if w.depth == 3 {
		panic(errors.New("bottom"))
	}
	w.depth++
	w.walk()
}

func (w *walker) leave() {
	frames("leave")
	if w.depth == 2 {
		recover()
	}
	w.depth--
}

func rethrow() {
	defer func() { frames("rethrown"); recover() }()
	defer func() {
		r := recover()
		frames("caught")
		panic(r)
	}()
	panic("again")
}

func main() {
	three()
	func() { defer func() { recover() }(); recoverInside() }()
	fmt.Println(replaced())
	func() { defer func() { recover() }(); (&walker{}).walk() }()
	rethrow()
}
