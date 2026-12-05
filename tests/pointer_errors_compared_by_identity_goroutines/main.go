package main

import (
	"errors"
	"fmt"
)

// A *P converted to error is one error however many times it is
// converted: == and errors.Is find a sentinel declared as a pointer, and
// two pointers to equal values stay two errors (#527). Each conversion
// boxed a copy of the P, and no two copies were the same error. The
// goroutine makes the program use thread-safe cells.

type P struct{ msg string }

func (p *P) Error() string { return "P:" + p.msg }

var ErrP = &P{"sentinel"}

type Code struct {
	code int
	tags []string
}

func (c *Code) Error() string { return fmt.Sprintf("code %d", c.code) }

func get(i int) error {
	switch i {
	case 0:
		return ErrP
	case 1:
		return fmt.Errorf("wrap: %w", ErrP)
	case 2:
		return &P{"sentinel"}
	}
	return nil
}

func same(a, b error) bool { return a == b }

func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done
	shared := &P{"same"}
	var a, b error = shared, shared
	fmt.Println(a == b, same(shared, shared), errors.Is(a, shared))
	fmt.Println(get(0) == ErrP, errors.Is(get(1), ErrP), get(2) == ErrP, errors.Is(get(2), ErrP))
	var target *P
	fmt.Println(errors.As(get(1), &target), target == ErrP, target.msg)
	shared.msg = "changed"
	fmt.Println(a, b)
	c1, c2 := &Code{code: 1}, &Code{code: 1}
	var e1, e2 error = c1, c2
	fmt.Println(e1 == e2, e1 == error(c1), errors.Is(fmt.Errorf("x: %w", e1), c1), errors.Is(e1, c2))
}
