package main

import (
	"errors"
	"fmt"
)

func check(n int) error {
	if n > 1 {
		return errors.New("big")
	}
	return nil
}

func main() {
	if err := check(2); err != nil {
		fmt.Print(err, err, "\n")
	}
}
