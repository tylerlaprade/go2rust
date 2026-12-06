// Package dep wraps its sentinel error with fmt.Errorf.
package dep

import (
	"errors"
	"fmt"
)

var ErrTooBig = errors.New("too big")

func Check(n int) error {
	if n > 10 {
		return fmt.Errorf("total %d: %w", n, ErrTooBig)
	}
	return nil
}
