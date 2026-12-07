// A goroutine calls a function with a deferred call that returns an
// interface{} value into its named result.
package main

import "fmt"

func first(xs []any) (v any, ok bool) {
	defer func() { ok = v != nil }()
	for _, x := range xs {
		return x, false
	}
	return nil, false
}

func main() {
	done := make(chan string)
	go func() {
		v, ok := first([]any{"go", 1})
		w, ok2 := first(nil)
		done <- fmt.Sprint(v, ok, w, ok2)
	}()
	fmt.Println(<-done)
}
