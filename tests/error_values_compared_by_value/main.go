package main

import (
	"errors"
	"fmt"
)

type Code int

func (c Code) Error() string { return fmt.Sprint("code ", int(c)) }

type Pair struct{ A, B int }

func (p Pair) Error() string { return fmt.Sprint("pair ", p.A, p.B) }

type Kind string

func (k Kind) Error() string { return string(k) }

var ErrSentinel = errors.New("sentinel")

func main() {
	var err error = Code(7)
	fmt.Println(err == Code(7), err == Code(8), errors.Is(err, Code(7)), errors.Is(err, Code(8)))
	wrapped := fmt.Errorf("wrap: %w", err)
	fmt.Println(errors.Is(wrapped, Code(7)), errors.Is(wrapped, Code(1)))
	fmt.Println(errors.Is(fmt.Errorf("x: %w", Pair{1, 2}), Pair{1, 2}), errors.Is(Pair{1, 2}, Pair{2, 1}))
	joined := errors.Join(Kind("a"), Kind("b"))
	fmt.Println(errors.Is(joined, Kind("b")), errors.Is(joined, Kind("c")), errors.Is(joined, Code(7)))
	fmt.Println(errors.Is(fmt.Errorf("s: %w", ErrSentinel), ErrSentinel), errors.Is(err, ErrSentinel))
	var c Code
	if errors.As(wrapped, &c) {
		fmt.Println("as", c)
	}
}
