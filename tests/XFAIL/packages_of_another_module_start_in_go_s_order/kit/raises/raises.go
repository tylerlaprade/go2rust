package raises

import (
	"fmt"

	"example.com/kit/shared"
)

func init() {
	shared.Level *= 10
	fmt.Println("raises:", shared.Level)
}

const Name = "raises"
