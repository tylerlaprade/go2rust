package main

import (
	"errors"
	"fmt"
	"sync"
)

var ErrTransient = errors.New("transient")

type CodeError struct{ Code int }

func (e CodeError) Error() string { return fmt.Sprintf("code %d", e.Code) }

func (e CodeError) Is(target error) bool {
	if target == ErrTransient {
		return e.Code == 429 || e.Code == 503
	}
	t, ok := target.(CodeError)
	return ok && t.Code == e.Code
}

func call(i int) error {
	codes := []int{200, 429, 404, 503}
	if c := codes[i%len(codes)]; c != 200 {
		return fmt.Errorf("call %d: %w", i, CodeError{c})
	}
	return nil
}

func main() {
	var wg sync.WaitGroup
	results := make([]string, 8)
	for i := range results {
		wg.Add(1)
		go func(i int) {
			defer wg.Done()
			err := call(i)
			results[i] = fmt.Sprint(i, " ", errors.Is(err, ErrTransient), " ", errors.Is(err, CodeError{404}))
		}(i)
	}
	wg.Wait()
	for _, r := range results {
		fmt.Println(r)
	}
}
