package main

import (
	"errors"
	"fmt"
	"io"
	"os"
	"strconv"
)

// errors.As(err, &t), with t of an interface of the program's own, tries
// every type that implements it: the program's *netErr, and
// *strconv.NumError for interface{ error; Unwrap() error }. Only type
// assertions and type switches asked for those types' impls of the
// interface's trait, so the program did not build.

type TempError interface {
	error
	Temporary() bool
}

type Wrapper interface {
	error
	Unwrap() error
}

type netErr struct{ temp bool }

func (n *netErr) Error() string   { return fmt.Sprintf("net error (temp=%v)", n.temp) }
func (n *netErr) Temporary() bool { return n.temp }

func fetch(i int) error {
	switch i {
	case 0:
		return nil
	case 1:
		return &netErr{true}
	case 2:
		return fmt.Errorf("wrapped: %w", &netErr{false})
	case 3:
		_, err := strconv.Atoi("x1")
		return err
	}
	return io.ErrUnexpectedEOF
}

func main() {
	for i := 0; i < 5; i++ {
		err := fetch(i)
		var te TempError
		var w Wrapper
		if errors.As(err, &te) {
			fmt.Println(i, "temporary:", te.Temporary())
		} else if errors.As(err, &w) {
			fmt.Println(i, "wraps:", w.Unwrap())
		} else {
			fmt.Println(i, err, errors.Is(err, io.ErrUnexpectedEOF))
		}
	}
	_, err := os.Open("/nonexistent/go2rust/file")
	fmt.Println(errors.Is(err, os.ErrNotExist))
}
