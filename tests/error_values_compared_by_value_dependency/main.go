package main

import (
	"errors"
	"fmt"

	"example.com/errvalues/dep"
)

type local struct{ n int }

func (l local) Error() string { return fmt.Sprint("local ", l.n) }

func classify(err error) string {
	switch err {
	case nil:
		return "nil"
	case dep.Pair{1, 2}:
		return "pair"
	case local{3}:
		return "local"
	}
	return "other"
}

func main() {
	err := fmt.Errorf("main: %w", dep.Code(4))
	fmt.Println(errors.Is(err, dep.Code(4)), errors.Is(err, dep.Code(5)), errors.Is(dep.Fail(0), nil))
	fmt.Println(dep.Both() == dep.Pair{1, 2}, dep.Both() == error(dep.Pair{2, 1}))
	fmt.Println(classify(nil), classify(dep.Both()), classify(local{3}), classify(local{4}))
	var e error = local{3}
	fmt.Println(e == local{3}, errors.Is(fmt.Errorf("w: %w", e), local{3}))
}
