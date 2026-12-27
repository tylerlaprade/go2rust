package app

import (
	"fmt"

	"example.com/next"
)

func Greeting(name string) string { return fmt.Sprintf("%s says hello to %s", name, next.Name()) }
