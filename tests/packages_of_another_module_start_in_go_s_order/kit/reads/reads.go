package reads

import (
	"fmt"

	"example.com/kit/shared"
)

var Before = shared.Level

func init() {
	shared.Level++
	fmt.Println("reads:", Before, shared.Level)
}
