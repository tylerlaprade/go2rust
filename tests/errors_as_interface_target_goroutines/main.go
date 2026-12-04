package main

import (
	"errors"
	"fmt"
	"sync"
)

type temporary interface{ Temporary() bool }

type coded interface {
	error
	Code() int
}

type netErr struct{ msg string }

func (e *netErr) Error() string   { return e.msg }
func (e *netErr) Temporary() bool { return true }

type httpErr struct{ status int }

func (e httpErr) Error() string   { return fmt.Sprintf("status %d", e.status) }
func (e httpErr) Code() int       { return e.status }
func (e httpErr) Temporary() bool { return e.status == 503 }

func attempt(i int) error {
	switch i % 4 {
	case 0:
		return fmt.Errorf("attempt %d: %w", i, &netErr{"reset"})
	case 1:
		return fmt.Errorf("attempt %d: %w", i, httpErr{503})
	case 2:
		return errors.Join(errors.New("first"), httpErr{404})
	}
	return errors.New("plain")
}

func main() {
	results := make([]string, 8)
	var wg sync.WaitGroup
	for i := range results {
		wg.Add(1)
		go func(i int) {
			defer wg.Done()
			err := attempt(i)
			var t temporary
			var c coded
			line := fmt.Sprint(i, " temporary:", errors.As(err, &t))
			if t != nil {
				line += fmt.Sprint(" ", t.Temporary())
			}
			line += fmt.Sprint(" coded:", errors.As(err, &c))
			if c != nil {
				line += fmt.Sprint(" ", c.Code(), " ", c)
			}
			results[i] = line
		}(i)
	}
	wg.Wait()
	for _, r := range results {
		fmt.Println(r)
	}
}
