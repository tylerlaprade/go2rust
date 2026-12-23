package main

import (
	"errors"
	"fmt"
)

func main() {
	err := fmt.Errorf("open x: %w", errors.ErrUnsupported)
	fmt.Println(err)
	fmt.Println(errors.Is(err, errors.ErrUnsupported), errors.ErrUnsupported == nil)
	fmt.Println(errors.Is(nil, errors.ErrUnsupported))
}
