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

// Phase has no equality in Rust, and Outer gets its Error from Leaf:
// errors.Is compares each as the same error only, and both still build.
type Phase complex128

func (p Phase) Error() string { return "phase" }

type Leaf struct{ N int }

func (l Leaf) Error() string { return fmt.Sprint("leaf ", l.N) }

type Outer struct{ Leaf }

// Grade is defined from an alias of int, and compares as an int does.
type Integer = int

type Grade Integer

func (g Grade) Error() string { return fmt.Sprint("grade ", int(g)) }

// ERRCode's name spells a placeholder of the equality helper.
type ERRCode int

func (c ERRCode) Error() string { return "errcode" }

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
	var ph error = Phase(1)
	fmt.Println(errors.Is(ph, ph), errors.Is(Leaf{1}, Leaf{1}), Outer{Leaf{2}}.Error())
	fmt.Println(errors.Is(fmt.Errorf("g: %w", Grade(2)), Grade(2)), errors.Is(Grade(2), Grade(3)), Grade(1) < Grade(2))
	fmt.Println(errors.Is(ERRCode(1), ERRCode(1)), errors.Is(ERRCode(1), ERRCode(2)))
}
