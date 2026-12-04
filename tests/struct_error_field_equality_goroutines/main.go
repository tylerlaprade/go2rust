package main

import (
	"errors"
	"fmt"
	"io"
)

// Structs with an error field compare with ==, as Go compares each field:
// two errors are equal when they are the same error, or equal values of an
// error type whose value is the error. Such a struct can key a map.

type code int

func (c code) Error() string { return fmt.Sprintf("code %d", int(c)) }

type result struct {
	id  int
	err error
}

var errBusy = errors.New("busy")

func main() {
	a := result{1, errBusy}
	b := result{1, errBusy}
	c := result{1, errors.New("busy")}
	d := result{2, nil}
	fmt.Println(a == b, a == c, d == result{2, nil}, d == a)
	fmt.Println(result{3, code(7)} == result{3, code(7)}, result{3, code(7)} == result{3, code(8)})
	fmt.Println(result{4, io.EOF} == result{4, io.EOF}, result{4, io.EOF} == result{4, fmt.Errorf("wrapped: %w", io.EOF)})

	seen := map[result]int{a: 1, d: 2, {3, code(7)}: 3}
	fmt.Println(seen[b], seen[c], seen[result{2, nil}], seen[result{3, code(7)}], seen[result{1, io.EOF}], len(seen))
	seen[result{1, errBusy}]++
	seen[result{1, errors.New("busy")}] = 10
	fmt.Println(seen[a], len(seen))

	ch := make(chan result, 4)
	go func() {
		for _, r := range []result{a, c, d, {3, code(7)}} {
			ch <- r
		}
		close(ch)
	}()
	var results []result
	for r := range ch {
		results = append(results, r)
	}
	for i, r := range results {
		for j, s := range results {
			if i < j && r == s {
				fmt.Println("duplicate", i, j)
			}
		}
	}
	fmt.Println("done")
}
