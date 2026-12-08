// An error another package wraps, with fmt.Errorf's %w, errors.Join or its
// own type's Unwrap method, unwraps here as it does there: errors.Is and
// errors.As find what it wraps, and the other package finds what this one
// wrapped around its errors.
package main

import (
	"errors"
	"fmt"
	"sync"

	"example.com/chainacrossg/dep"
)

func main() {
	for _, n := range []int{5, 11, -3} {
		err := dep.Check(n)
		var le *dep.LimitError
		fmt.Println(err != nil, errors.Is(err, dep.ErrTooBig), errors.Is(err, dep.ErrNegative), errors.As(err, &le))
		if le != nil {
			fmt.Println(" limit", le.Limit, errors.Unwrap(le.Err) == dep.ErrTooBig)
		}
		wrapped := fmt.Errorf("main: %w", err)
		fmt.Println(" wrapped:", wrapped, dep.IsTooBig(wrapped), errors.Is(wrapped, dep.ErrNegative))
	}
	joined := errors.Join(errors.New("local"), dep.Check(20))
	fmt.Println(dep.IsTooBig(joined), errors.Is(joined, dep.ErrTooBig))
	fmt.Println(errors.Unwrap(fmt.Errorf("x: %w", dep.ErrTooBig)) == dep.ErrTooBig)

	// Workers check their own numbers and wrap what dep gives them.
	errs := make([]error, 4)
	var wg sync.WaitGroup
	for i := range errs {
		wg.Add(1)
		go func() {
			defer wg.Done()
			if err := dep.Check(i*7 - 3); err != nil {
				errs[i] = fmt.Errorf("worker %d: %w", i, err)
			}
		}()
	}
	wg.Wait()
	for _, err := range errs {
		fmt.Println(err != nil, dep.IsTooBig(err), errors.Is(err, dep.ErrNegative))
	}
}
