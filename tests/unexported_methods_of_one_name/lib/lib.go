package lib

import "fmt"

type I interface{ m() string }

type T struct{ N int }

func (t T) m() string { return fmt.Sprint("lib.m ", t.N) }

func Call(i I) string { return i.m() }

func Is(v any) bool { _, ok := v.(I); return ok }

type Both interface {
	I
	Other() int
}
