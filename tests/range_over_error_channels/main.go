// A value ranged out of a channel of error is an error variable of its
// own: it prints, compares to nil, and goes through errors.Is and As,
// whether the channel is a variable, a range variable or a field. A value
// of a type with an Error method is sent as the error it converts to.
package main

import (
	"errors"
	"fmt"
	"sort"
	"sync"
)

var ErrRetry = errors.New("retry")

type CodeError struct{ Code int }

func (e *CodeError) Error() string { return fmt.Sprintf("code %d", e.Code) }

type ValueError struct{ s string }

func (v ValueError) Error() string { return "value " + v.s }

type Worker struct {
	name string
	errs chan error
}

func main() {
	a := make(chan error, 5)
	a <- errors.New("x")
	a <- nil
	a <- fmt.Errorf("wrapped: %w", ErrRetry)
	held := &CodeError{Code: 7}
	a <- held
	a <- ValueError{"v"}
	close(a)
	for err := range a {
		if err == nil {
			fmt.Println("direct: no error")
			continue
		}
		fmt.Println("direct:", err, errors.Is(err, ErrRetry))
	}

	workers := []*Worker{{name: "w1", errs: make(chan error, 2)}, {name: "w2", errs: make(chan error, 2)}}
	var wg sync.WaitGroup
	for i, w := range workers {
		wg.Add(1)
		go func() {
			defer wg.Done()
			defer close(w.errs)
			w.errs <- &CodeError{Code: 400 + i}
			if i == 1 {
				w.errs <- ErrRetry
			}
		}()
	}
	wg.Wait()
	var lines []string
	for _, w := range workers {
		for err := range w.errs {
			var ce *CodeError
			switch {
			case errors.As(err, &ce):
				lines = append(lines, fmt.Sprintf("%s: code error %d (%v)", w.name, ce.Code, err))
			case errors.Is(err, ErrRetry):
				lines = append(lines, w.name+": "+err.Error())
			}
		}
	}
	sort.Strings(lines)
	for _, l := range lines {
		fmt.Println(l)
	}

	chans := []<-chan error{}
	for i := 0; i < 2; i++ {
		c := make(chan error, 1)
		c <- fmt.Errorf("from %d", i)
		close(c)
		chans = append(chans, c)
	}
	for _, ec := range chans {
		for err := range ec {
			kept := err
			err = nil
			fmt.Println("nested:", kept, err == nil)
		}
	}
}
