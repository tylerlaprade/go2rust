package util

import (
	_ "embed"
	"errors"
	"flag"
)

//go:embed data.txt
var Data string

var Order = note("b/util")

var Err = errors.New("b/util")

var Flag = flag.Int("n2", 2, "from b/util")

type T struct{ N int }

func (t T) String() string { return "b/util" }

func (t T) secret() string { return "secret b/util" }

type Secret interface{ secret() string }

type Pair[E any] struct{ A, B E }

func (p Pair[E]) Name() string { return "b/util" }

type key struct{}

var Key any = key{}

func Reveal(v any) string {
	if s, ok := v.(Secret); ok {
		return s.secret()
	}
	return "b/util: no"
}

func note(s string) string { println("init", s); return s }

func init() { println("init func", "b/util") }
