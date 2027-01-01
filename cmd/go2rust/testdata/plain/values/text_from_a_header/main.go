package main

import (
	"errors"
	"fmt"
)

func first(all []string) (string, error) {
	if s := all[0]; s != "" {
		return s, nil
	}
	return "", errors.New("empty")
}

func reason(all []string) error {
	if s := all[0]; s != "" {
		return errors.New(s)
	}
	return nil
}

func main() {
	s, err := first([]string{"a"})
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Println(s)
	if err := reason([]string{"b"}); err != nil {
		fmt.Println(err)
	}
}
