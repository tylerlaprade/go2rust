// Package c has a type named like a Rust import, Duration, one of its own
// named Duration_ beside it, and a variable named Duration__, so Duration is
// Duration___ in Rust.
package c

import "fmt"

type Duration int64

type Duration_ string

func (d Duration) String() string { return fmt.Sprint(int64(d), "ticks") }

var Duration__ = Duration(2)

func Label() Duration_ { return Duration_(fmt.Sprint("label ", Duration__)) }
