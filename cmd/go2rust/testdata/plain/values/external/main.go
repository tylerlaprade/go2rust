package main

import (
	"errors"
	"fmt"
	"strconv"
)

func checked(s string) (int, error) {
	v, err := strconv.Atoi(s)
	if err != nil {
		return v, fmt.Errorf("read: %w", err)
	}
	return v, nil
}
func main() {
	for _, s := range []string{"17", "bad", "-99999999999999999999999", "99999999999999999999999"} {
		v, err := checked(s)
		if err != nil {
			fmt.Println(v, err, errors.Is(err, strconv.ErrSyntax), errors.Is(err, strconv.ErrRange))
			continue
		}
		fmt.Println(v)
	}
}
