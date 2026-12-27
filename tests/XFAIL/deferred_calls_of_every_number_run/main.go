package main

import (
	"errors"
	"fmt"
	"iter"
	"runtime"
	"strings"
)

type big struct{ words [8]int }

func attempt(name string, f func()) {
	defer func() { fmt.Printf("%s: recovered %v\n", name, recover()) }()
	f()
	fmt.Println(name, "returned")
}

func one(log *[]string, fails bool) {
	defer func() {
		*log = append(*log, "deferred")
		if fails {
			panic("in the deferred call")
		}
	}()
	*log = append(*log, "body")
}

func oneAfterAPanic(log *[]string) {
	defer func() {
		*log = append(*log, fmt.Sprint("deferred ", recover()))
		panic("again")
	}()
	panic("first")
}

func looped(log *[]string, n, fails int) (sum int) {
	for i := range n {
		defer func() {
			*log = append(*log, fmt.Sprint(i))
			sum += i
			if i == fails {
				panic(fmt.Sprint("at ", i))
			}
		}()
	}
	return 100
}

func loopedOnce(log *[]string, n int) (sum int) {
	for i := range n {
		func() {
			defer func() { sum += i }()
			if i%3 == 0 {
				return
			}
			*log = append(*log, fmt.Sprint(i))
		}()
	}
	return
}

func paths(log *[]string, second, third, fails bool) (r string) {
	defer func() { r += fmt.Sprint(" one ", recover()) }()
	if second {
		defer func() { r += " two" }()
	}
	if third {
		b := big{[8]int{1, 2, 3, 4, 5, 6, 7, 8}}
		defer func() {
			b.words[0]++
			r += fmt.Sprint(" three ", b.words)
		}()
	}
	if fails {
		panic("paths")
	}
	return "ok"
}

func none(on bool) (r int) {
	if on {
		defer func() { r = 7 }()
	}
	return 3
}

func large(b big) (r int) {
	defer func() { r += b.words[7] }()
	b.words[7] = 5
	return 1
}

func arguments(log *[]string) {
	b := big{}
	for i := range 3 {
		b.words[i] = i
		defer func(b big, s string) { *log = append(*log, fmt.Sprint(b.words, s)) }(b, strings.Repeat("x", i))
	}
}

func counted(n int) iter.Seq[int] {
	return func(yield func(int) bool) {
		defer func() { fmt.Println("iterator done") }()
		for i := range n {
			if !yield(i) {
				return
			}
		}
	}
}

func ranged(log *[]string, before, after bool, fails int) (err error) {
	if before {
		defer func() { *log = append(*log, "before") }()
	}
	for i := range counted(4) {
		defer func() {
			*log = append(*log, fmt.Sprint("range ", i))
			if r := recover(); r != nil {
				err = fmt.Errorf("range %d: %v", i, r)
			}
		}()
		for j := range counted(2) {
			defer func() { *log = append(*log, fmt.Sprint("inner ", i, j)) }()
		}
		if i == fails {
			panic(fmt.Sprint("body ", i))
		}
	}
	if after {
		defer func() { *log = append(*log, "after") }()
	}
	return errors.New("end")
}

func nested(log *[]string, depth int) {
	defer func() {
		*log = append(*log, fmt.Sprint("out ", depth))
		if depth == 2 {
			fmt.Println("recovered", recover())
		}
	}()
	if depth == 5 {
		var m map[string]int
		m["x"] = 1
	}
	if depth%2 == 1 {
		defer nested(log, depth+1)
		return
	}
	nested(log, depth+1)
}

func exits(log *[]string, extra bool) {
	done := make(chan bool)
	go func() {
		defer close(done)
		if extra {
			defer func() { *log = append(*log, fmt.Sprint("extra ", recover())) }()
		}
		defer func() {
			*log = append(*log, "exiting")
			if extra {
				panic("while exiting")
			}
		}()
		runtime.Goexit()
	}()
	<-done
}

func nilCall(second bool) {
	var f func()
	defer func() { fmt.Println("runs") }()
	if second {
		defer func() { fmt.Println("runs too") }()
	}
	defer f()
	fmt.Println("the body ends")
}

func main() {
	var log []string
	show := func() {
		fmt.Println(strings.Join(log, ", "))
		log = nil
	}
	for _, fails := range []bool{false, true} {
		attempt("one", func() { one(&log, fails) })
		show()
	}
	attempt("one after a panic", func() { oneAfterAPanic(&log) })
	show()
	for _, c := range [][2]int{{0, -1}, {1, -1}, {2, -1}, {5, -1}, {1, 0}, {5, 0}, {5, 2}, {5, 4}} {
		attempt("looped", func() { fmt.Println(looped(&log, c[0], c[1])) })
		show()
	}
	fmt.Println(loopedOnce(&log, 10))
	show()
	for i := range 8 {
		attempt("paths", func() { fmt.Println(paths(&log, i&1 != 0, i&2 != 0, i&4 != 0)) })
	}
	fmt.Println(none(false), none(true), large(big{}))
	arguments(&log)
	show()
	for i := range 4 {
		for _, fails := range []int{-1, 0, 2} {
			attempt("ranged", func() { fmt.Println(ranged(&log, i&1 != 0, i&2 != 0, fails)) })
			show()
		}
	}
	attempt("nested", func() { nested(&log, 0) })
	show()
	exits(&log, false)
	show()
	exits(&log, true)
	show()
	attempt("nil", func() { nilCall(false) })
	attempt("nil", func() { nilCall(true) })
}
