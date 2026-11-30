// Package c has a type named like a Rust import, Duration, and one of its own
// named Duration_ beside it.
package c

import "fmt"

type Duration int64

type Duration_ string

func (d Duration) String() string { return fmt.Sprint(int64(d), "ticks") }

func Label() Duration_ { return "label" }
