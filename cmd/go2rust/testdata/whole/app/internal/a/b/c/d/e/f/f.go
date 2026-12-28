package f

import (
	"errors"
	"strings"
)

var ErrEmpty = errors.New("empty")

func Loud(s string) (string, error) {
	if s == "" {
		return "", ErrEmpty
	}
	return strings.ToUpper(s), nil
}
