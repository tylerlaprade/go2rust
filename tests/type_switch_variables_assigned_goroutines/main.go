// A type switch variable is a new variable: a clause that assigns to it
// leaves the switched value alone, for an interface{} and an error, and
// returns its own value.
package main

import (
	"errors"
	"fmt"
	"sync"
)

func norm(v any) any {
	switch x := v.(type) {
	case int, string:
		x = fmt.Sprint("n:", x)
		return x
	default:
		x = "other"
		return x
	}
}

func wrapErr(e error) error {
	switch x := e.(type) {
	case nil:
		return nil
	default:
		x = fmt.Errorf("wrapped: %w", x)
		return x
	}
}

func main() {
	var mu sync.Mutex
	var v any = 3
	r := norm(v)
	var s any = 2.5
	r2 := norm(s)
	e := errors.New("base")
	w := wrapErr(e)
	mu.Lock()
	fmt.Println(v, r, s, r2, e, w, errors.Is(w, e))
	mu.Unlock()
}
