package util

import (
	_ "embed"
	"errors"
	"flag"
)

//go:embed data.txt
var Data string

var Order = note("util")

var Err = errors.New("util")

var Flag = flag.Int("n3", 3, "from util")

type T struct{ N int }

func (t T) String() string { return "util" }

func (t T) secret() string { return "secret util" }

type Secret interface{ secret() string }

type Pair[E any] struct{ A, B E }

func (p Pair[E]) Name() string { return "util" }

type key struct{}

var Key any = key{}

func Reveal(v any) string {
	if s, ok := v.(Secret); ok {
		return s.secret()
	}
	return "util: no"
}

func note(s string) string { println("init", s); return s }

func init() { println("init func", "util") }
