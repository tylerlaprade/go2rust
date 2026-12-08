// Package dep panics with values of many kinds and does not recover.
package dep

import (
	"errors"
	"fmt"
)

type Code struct {
	N    int
	Note string
}

var ErrBad = errors.New("bad input")

func Fail(v any) { panic(v) }

func FailCode(n int) { panic(Code{n, "code"}) }

func FailPtr(n int) { panic(&Code{n, "pointer"}) }

func FailErr(n int) { panic(fmt.Errorf("step %d: %w", n, ErrBad)) }

func FailInt(n int) { panic(n * 2) }
