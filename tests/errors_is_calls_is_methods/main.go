package main

import (
	"errors"
	"fmt"
)

var (
	ErrClient = errors.New("client error")
	ErrServer = errors.New("server error")
)

// HTTPError matches the class of its status code.
type HTTPError struct {
	Code int
	Path string
}

func (e *HTTPError) Error() string { return fmt.Sprintf("%s: status %d", e.Path, e.Code) }

func (e *HTTPError) Is(target error) bool {
	switch target {
	case ErrClient:
		return e.Code >= 400 && e.Code < 500
	case ErrServer:
		return e.Code >= 500
	}
	return false
}

// NotFoundError matches another NotFoundError with the same key, or any
// NotFoundError when the target's key is empty.
type NotFoundError struct{ Key string }

func (e NotFoundError) Error() string { return "not found: " + e.Key }

func (e NotFoundError) Is(target error) bool {
	t, ok := target.(NotFoundError)
	return ok && (t.Key == "" || t.Key == e.Key)
}

// RetryError matches whatever its cause matches.
type RetryError struct {
	Attempts int
	Cause    error
}

func (e *RetryError) Error() string {
	return fmt.Sprintf("after %d attempts: %v", e.Attempts, e.Cause)
}

func (e *RetryError) Is(target error) bool { return errors.Is(e.Cause, target) }

func fetch(path string) error {
	switch path {
	case "/missing":
		return &HTTPError{404, path}
	case "/boom":
		return &HTTPError{503, path}
	case "/key":
		return fmt.Errorf("lookup %q: %w", path, NotFoundError{"zz"})
	}
	return nil
}

func main() {
	for _, p := range []string{"/missing", "/boom", "/key", "/ok"} {
		err := fetch(p)
		fmt.Println(p, errors.Is(err, ErrClient), errors.Is(err, ErrServer), errors.Is(err, NotFoundError{}), errors.Is(err, NotFoundError{"yy"}))
	}
	wrapped := fmt.Errorf("handler: %w", fetch("/boom"))
	retry := &RetryError{3, wrapped}
	fmt.Println(retry, errors.Is(retry, ErrServer), errors.Is(retry, ErrClient))
	joined := errors.Join(errors.New("first"), fetch("/key"))
	fmt.Println(errors.Is(joined, NotFoundError{"zz"}), errors.Is(joined, ErrClient))
	var he *HTTPError
	fmt.Println(errors.As(wrapped, &he), he.Code)
}
