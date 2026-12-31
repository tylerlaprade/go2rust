package main

import (
	"errors"
	"fmt"
	"strconv"
)

var errMissing = errors.New("missing")

func wrap(s string) string { return "<" + s + ">" }

func describe(n int) string { return "number " + strconv.Itoa(n) }

func context(n int) int { return n + 1 }

func same_failure(n int) bool { return n == 1 }

type Failure struct{ Code int }

func find(n int) error {
	if n == 0 {
		return errMissing
	}
	return fmt.Errorf("find: %w", errMissing)
}

func parse(s string) (int, error) {
	n, err := strconv.Atoi(s)
	if err != nil {
		return 0, fmt.Errorf("parse: %w", err)
	}
	return n, nil
}

func main() {
	atoi, message, is_failure := 1, "local", 2
	fmt.Println(wrap(message), describe(atoi), context(is_failure), same_failure(1), Failure{3}.Code)
	for i := 0; i < 2; i++ {
		err := find(i)
		fmt.Println(err, errors.Is(err, errMissing))
	}
	for _, s := range []string{"12", "x"} {
		n, err := parse(s)
		fmt.Println(n, err)
	}
}
