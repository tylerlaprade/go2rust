// An interface parameter, of one of the program's interfaces, of error or
// of io.Writer, is a variable of its own: a closure that captured it keeps
// the value the caller passed when the caller assigns its own variable
// later, as h = mw(h) does in a middleware chain, and an assignment to the
// parameter doesn't reach the caller.
package main

import (
	"errors"
	"fmt"
	"io"
	"strings"
)

type Handler interface{ Serve(depth int) string }

type HandlerFunc func(depth int) string

func (f HandlerFunc) Serve(depth int) string { return f(depth) }

type Middleware func(Handler) Handler

func wrap(tag string) Middleware {
	return func(next Handler) Handler {
		return HandlerFunc(func(depth int) string {
			if depth > 5 {
				return "too deep"
			}
			return tag + "(" + next.Serve(depth+1) + ")"
		})
	}
}

func replace(h Handler) string {
	h = HandlerFunc(func(int) string { return "replaced" })
	return h.Serve(0)
}

func later(err error) func() error {
	return func() error { return err }
}

func writer(w io.Writer) func(string) {
	return func(s string) { io.WriteString(w, s) }
}

func main() {
	var h Handler = HandlerFunc(func(int) string { return "core" })
	mws := []Middleware{wrap("a"), wrap("b")}
	for i := len(mws) - 1; i >= 0; i-- {
		h = mws[i](h)
	}
	fmt.Println(h.Serve(0))
	fmt.Println(replace(h), h.Serve(0))
	err := errors.New("first")
	get := later(err)
	err = errors.New("second")
	fmt.Println(get(), err)
	var a, b strings.Builder
	var w io.Writer = &a
	put := writer(w)
	w = &b
	put("hello")
	fmt.Println(a.String(), b.Len(), w != nil)

	// The same in a goroutine, so every value is behind a lock.
	done := make(chan string)
	go func() {
		var g Handler = HandlerFunc(func(int) string { return "inner" })
		g = wrap("x")(g)
		done <- g.Serve(0)
	}()
	fmt.Println(<-done)
}
