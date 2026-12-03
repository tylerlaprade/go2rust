package main

import (
	"errors"
	"fmt"
)

// A package-level pointer to a struct prints as &{...}, and one to an
// error type converts to error, returned, wrapped with %w and found by
// errors.As, as a local pointer does.
type CodeErr struct{ Code int }

func (e *CodeErr) Error() string { return fmt.Sprint("code ", e.Code) }

var ErrNotFound = &CodeErr{404}
var ErrGone = &CodeErr{410}

type Config struct {
	Name string
	Port int
}

var Default = &Config{"svc", 80}

func find(k string) error {
	switch k {
	case "b":
		return ErrNotFound
	case "c":
		return fmt.Errorf("wrapped: %w", ErrGone)
	case "d":
		var err error = ErrGone
		return err
	}
	return nil
}

// The same program with a goroutine, so every value is behind a lock.
func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done

	for _, k := range []string{"a", "b", "c", "d"} {
		err := find(k)
		var ce *CodeErr
		if errors.As(err, &ce) {
			fmt.Println(k, err, ce.Code)
		} else {
			fmt.Println(k, err)
		}
	}
	ErrGone.Code = 499
	fmt.Println(find("c"), ErrGone)
	Default.Port++
	fmt.Println(Default, *Default)
	fmt.Printf("%v %+v\n", Default, Default)
}
