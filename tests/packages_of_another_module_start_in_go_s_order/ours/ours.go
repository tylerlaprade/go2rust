package ours

import (
	"fmt"

	"example.com/kit/shared"
)

var Level = shared.Level

func init() {
	fmt.Println("ours:", Level)
}
