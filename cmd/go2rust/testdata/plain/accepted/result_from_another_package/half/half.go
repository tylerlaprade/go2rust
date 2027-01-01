package half

import (
	"errors"
	"fmt"
)

func Of(n int) (int, error) {
	if n%2 != 0 {
		return 0, errors.New("odd")
	}
	return n / 2, nil
}

func Quarter(n int) int {
	h, err := Of(n)
	if err != nil {
		fmt.Println(err)
		return -1
	}
	return h / 2
}
