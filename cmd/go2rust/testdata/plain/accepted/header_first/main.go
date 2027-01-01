package main

import (
	"errors"
	"fmt"
)

func first(all []string) string {
	if x := all[0]; x != "" {
		return x
	}
	return "none"
}

func last(all []string) string {
	if x := all[len(all)-1]; x == "" {
		return "none"
	} else {
		return x + "!"
	}
}

func short(all []string) string {
	switch x := all[0]; len(x) {
	case 1:
		return x
	}
	return "long"
}

func check(n int) error {
	if n > 1 {
		return errors.New("big")
	}
	return nil
}

func run(n int) error {
	if err := check(n); err != nil {
		return err
	}
	return nil
}

func main() {
	all := []string{"a", "bc"}
	blank := []string{"", "b", ""}
	fmt.Println(first(all), last(all), short(all))
	fmt.Println(first(blank), last(blank), short(blank))
	for n := range 3 {
		if err := run(n); err != nil {
			fmt.Println(n, err)
		}
	}
}
