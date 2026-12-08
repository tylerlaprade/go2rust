// Package dep makes errors that wrap others and checks errors that other
// packages wrapped.
package dep

import (
	"errors"
	"fmt"
)

var ErrTooBig = errors.New("too big")
var ErrNegative = errors.New("negative")

// LimitError wraps the error that made a limit fail.
type LimitError struct {
	Limit int
	Err   error
}

func (e *LimitError) Error() string { return fmt.Sprintf("limit %d: %v", e.Limit, e.Err) }
func (e *LimitError) Unwrap() error { return e.Err }

func Check(n int) error {
	switch {
	case n < 0:
		return errors.Join(ErrNegative, fmt.Errorf("got %d", n))
	case n > 10:
		return &LimitError{10, fmt.Errorf("total %d: %w", n, ErrTooBig)}
	}
	return nil
}

// IsTooBig reports whether err, which another package may have wrapped,
// is ErrTooBig.
func IsTooBig(err error) bool { return errors.Is(err, ErrTooBig) }
