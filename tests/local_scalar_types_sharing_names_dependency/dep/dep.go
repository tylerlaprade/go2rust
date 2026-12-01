package dep

import "fmt"

type Mode bool

func Weight() string {
	type Mode int
	var x any = Mode(3)
	return fmt.Sprintf("%v %T", x, x)
}

func Label() string {
	type Mode string
	m := Mode("hot")
	return fmt.Sprint(m + "!")
}

func Flag() Mode { return true }
