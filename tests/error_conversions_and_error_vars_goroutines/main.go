package main

import (
	"errors"
	"fmt"
	"os"
)

type NotFound struct{ Name string }

func (e NotFound) Error() string { return e.Name + " not found" }

type Timeout struct{ Op string }

func (e *Timeout) Error() string { return e.Op + " timed out" }

var ErrClosed = errors.New("closed")

var lastErr error = ErrClosed

func find(name string) error {
	if name == "" {
		return error(NotFound{"<empty>"})
	}
	return nil
}

func passThrough(err error) error { return error(err) }

func describe(err error) string {
	if err == nil {
		return "ok"
	}
	return "error: " + err.Error()
}

func main() {
	wrapped := fmt.Errorf("open config: %w", fmt.Errorf("read: %w", os.ErrNotExist))
	depth := 0
	for e := error(wrapped); e != nil; e = errors.Unwrap(e) {
		depth++
		fmt.Println(depth, e)
	}

	var current error = wrapped
	var none error
	var copied error = none
	current = ErrClosed
	fmt.Println(current, copied == nil, errors.Is(wrapped, os.ErrNotExist))

	e1 := error(NotFound{"user"})
	var e2 error = error(&Timeout{"dial"})
	fmt.Println(describe(e1), describe(e2), describe(find("")), describe(find("x")))
	fmt.Println(passThrough(ErrClosed) == ErrClosed, error(ErrClosed) == lastErr)

	var nf NotFound
	if errors.As(error(e1), &nf) {
		fmt.Println("as:", nf.Name)
	}
	results := make(chan error, 2)
	go func() { results <- error(NotFound{"job"}) }()
	go func() { var err error = ErrClosed; results <- err }()
	got := map[string]bool{}
	for i := 0; i < 2; i++ {
		err := <-results
		got[err.Error()] = true
	}
	fmt.Println(got["job not found"], got["closed"])
	errs := []error{ErrClosed, nil, e2}
	var firstSet error = errs[0]
	fmt.Println(firstSet, describe(errs[1]))
}
