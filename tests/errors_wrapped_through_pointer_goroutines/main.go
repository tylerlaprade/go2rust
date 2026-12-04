package main

import (
	"errors"
	"fmt"
)

var ErrEmpty = errors.New("empty")

func wrap(err *error, op string) {
	if *err != nil {
		*err = fmt.Errorf("%s: %w", op, *err)
	}
}

func describe(err *error) string {
	if *err == nil {
		return "ok"
	}
	e := *err
	return "failed: " + e.Error() + " / " + (*err).Error()
}

func reset(err *error) error {
	old := *err
	*err = nil
	return old
}

func parse(s string) (n int, err error) {
	defer wrap(&err, "parse")
	if s == "" {
		return 0, ErrEmpty
	}
	for _, c := range s {
		if c < '0' || c > '9' {
			err = fmt.Errorf("bad digit %q", c)
			return
		}
		n = n*10 + int(c-'0')
	}
	return
}

func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done
	fmt.Println(parse("42"))
	fmt.Println(parse(""))
	_, err := parse("4x")
	fmt.Println(err)
	_, err2 := parse("")
	fmt.Println(errors.Is(err2, ErrEmpty), describe(&err2))
	p := &err2
	fmt.Println(*p, errors.Is(*p, ErrEmpty))
	old := reset(p)
	fmt.Println(old, err2, describe(&err2))
}
