package dep

import "fmt"

type Display interface {
	Show() string
}

type Any interface{}

type Box struct{ N int }

func (b Box) Show() string { return fmt.Sprint("box ", b.N) }

func Render(d Display) string { return "[" + d.Show() + "]" }

func Wrap(v Any) Any { return v }
