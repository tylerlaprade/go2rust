// A function with a deferred call that wraps its named result err declares
// another err in an inner block, fn, err := lookup(...), and returns from
// there: return nil, err sets the result, which the deferred call wraps,
// not the inner variable.
package main

import (
	"errors"
	"fmt"
)

var errMissing = errors.New("missing")

func lookup(m map[string]int, k string) (int, error) {
	if v, ok := m[k]; ok {
		return v, nil
	}
	return 0, fmt.Errorf("%q: %w", k, errMissing)
}

func sum(m map[string]int, keys ...string) (total int, err error) {
	defer func() {
		if err != nil {
			err = fmt.Errorf("sum: %w", err)
			total = -1
		}
	}()
	for _, k := range keys {
		v, err := lookup(m, k)
		if err != nil {
			return 0, err
		}
		if v < 0 {
			err := errors.New("negative")
			return v, err
		}
		total += v
	}
	return total, nil
}

func main() {
	m := map[string]int{"a": 1, "b": 2, "n": -5}
	fmt.Println(sum(m, "a", "b"))
	total, err := sum(m, "a", "z")
	fmt.Println(total, err, errors.Is(err, errMissing))
	fmt.Println(sum(m, "n"))
}
