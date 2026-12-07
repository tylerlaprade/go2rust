package main

import (
	"errors"
	"fmt"

	"example.com/rustvariantnames/status"
)

var (
	Err  = fmt.Errorf("main: %w", status.Err)
	None = 0
	Ok   = true
	Some = map[string]int{"x": 1}
)

func lookup(k string) (int, error) {
	if v, ok := Some[k]; ok {
		return v, nil
	}
	return None, Err
}

func main() {
	v, err := lookup("x")
	fmt.Println(v, err, Ok)
	v, err = lookup("y")
	fmt.Println(v, err, errors.Is(err, status.Err), err == Err)
	None = 5
	Ok = !Ok
	status.None = 7
	status.Some = append(status.Some, "c")
	fmt.Println(None, Ok, status.None, status.Ok, status.Some, status.Check(7), status.Check(1))
}
