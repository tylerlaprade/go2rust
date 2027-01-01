package main

import (
	"errors"
	"fmt"
)

func check(s string) error {
	if s == "" {
		return errors.New("empty")
	}
	return nil
}

func main() {
	names := []string{"a"}
	fmt.Println(names[0], check(names[0]) == nil)
}
