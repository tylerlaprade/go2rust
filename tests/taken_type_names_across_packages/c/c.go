// Package c has a type named like a Rust import, Duration, one of its own
// named Duration_ beside it, a variable named Duration__ and a function's
// local type named Duration___, so Duration is Duration____ in Rust.
package c

import "fmt"

type Duration int64

type Duration_ string

func (d Duration) String() string { return fmt.Sprint(int64(d), "ticks") }

var Duration__ = Duration(2)

func Label() Duration_ { return Duration_(fmt.Sprint("label ", Duration__)) }

// Count declares a local collection type with the next name Duration could
// take, so Duration moves past it here and where other packages name it.
func Count() int {
	type Duration___ []int
	return len(Duration___{1, 2, 3})
}
