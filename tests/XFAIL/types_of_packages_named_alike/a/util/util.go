package util

import (
	_ "embed"
	"errors"
	"flag"
)

//go:embed data.txt
var Data string

var Order = note("a/util")

var Err = errors.New("a/util")

var Flag = flag.Int("n1", 1, "from a/util")

type T struct{ N int }

func (t T) String() string { return "a/util" }

func (t T) secret() string { return "secret a/util" }

type Secret interface{ secret() string }

type Pair[E any] struct{ A, B E }

func (p Pair[E]) Name() string { return "a/util" }

type key struct{}

var Key any = key{}

func Reveal(v any) string {
	if s, ok := v.(Secret); ok {
		return s.secret()
	}
	return "a/util: no"
}

func note(s string) string { println("init", s); return s }

func init() { println("init func", "a/util") }
