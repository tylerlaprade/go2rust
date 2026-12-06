// Errors received from workers' channel, <-errs, are errors like any
// other: errors.Is, errors.As and %T take them directly.
package main

import (
	"errors"
	"fmt"
	"io"
	"sync"
)

type codeError struct{ code int }

func (e *codeError) Error() string { return fmt.Sprintf("code %d", e.code) }

func work(i int) error {
	switch i % 3 {
	case 0:
		return fmt.Errorf("worker %d: %w", i, io.EOF)
	case 1:
		return &codeError{400 + i}
	}
	return nil
}

func main() {
	errs := make(chan error)
	var wg sync.WaitGroup
	for i := 0; i < 6; i++ {
		wg.Add(1)
		go func(i int) {
			defer wg.Done()
			errs <- work(i)
		}(i)
	}
	go func() { wg.Wait(); close(errs) }()
	eofs, codes, nils := 0, 0, 0
	var ce *codeError
	for i := 0; i < 6; i++ {
		e := <-errs
		switch {
		case e == nil:
			nils++
		case errors.Is(e, io.EOF):
			eofs++
		case errors.As(e, &ce):
			codes++
		}
	}
	fmt.Println(eofs, codes, nils)
	last := make(chan error, 1)
	go func() { last <- &codeError{500} }()
	fmt.Println(errors.As(<-last, &ce), ce.code)
	go func() { last <- io.EOF }()
	fmt.Printf("%T %v\n", <-last, errors.Is(io.EOF, io.EOF))
}
