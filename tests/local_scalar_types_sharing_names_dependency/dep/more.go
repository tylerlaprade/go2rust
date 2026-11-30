package dep

import "fmt"

func Ratio() string {
	type Mode float64
	var m Mode = 0.5
	var x any = m * 3
	return fmt.Sprintf("%v %T %v", x, x, Flag())
}
