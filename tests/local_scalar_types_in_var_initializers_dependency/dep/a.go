package dep

import "fmt"

type Level bool

var Boxed = func() string {
	type Level int
	var x any = Level(3)
	return fmt.Sprintf("%v %T", x, x)
}()

func Flag() Level { return true }
