package dep

import "fmt"

var Other = func() string {
	type Level string
	var x any = Level("hi")
	n := Level("ptr")
	var p any = &n
	q := p.(*Level)
	return fmt.Sprintf("%v %T %v", x, x, *q)
}()
