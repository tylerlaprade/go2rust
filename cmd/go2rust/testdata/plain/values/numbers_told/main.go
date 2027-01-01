package main

import (
	"errors"
	"fmt"
	"strconv"
)

func straight(s string) (int, error) {
	return strconv.Atoi(s)
}

func double(s string) (int, error) {
	n, err := strconv.Atoi(s)
	if err != nil {
		return 0, err
	}
	if n == 7 {
		return 0, errors.New("seven is taken")
	}
	return n * 2, nil
}

func size(s string) error {
	if _, err := strconv.Atoi(s); err != nil {
		return fmt.Errorf("size %s: %w", s, err)
	}
	return nil
}

func main() {
	strconv.Atoi("dropped")
	for _, s := range []string{
		"", "0", "-0", "+0", "+", "-", "+-1", "-+1", "++1", "--1", " 1", "1 ", "7", "007", "1_000", "0x10", "1.0", "1e3", "a{b}",
		"9223372036854775807", "9223372036854775808", "-9223372036854775808", "-9223372036854775809", "+9223372036854775808",
		"9999999999999999999", "9999999999999999999x", "99999999999999999999", "99999999999999999999x", "-9999999999999999999x", "-99999999999999999999x",
		"18446744073709551615", "18446744073709551616", "18446744073709551615x", "18446744073709551616x", "00000000000000000000000000000012",
	} {
		n, err := straight(s)
		if err != nil {
			fmt.Println("straight", err)
		} else {
			fmt.Println("straight", n)
		}
		if twice, err := double(s); err == nil {
			fmt.Println("double", twice)
		} else {
			fmt.Println("double", err.Error())
		}
		if err := size(s); err != nil {
			fmt.Println(err)
		}
		if _, err := strconv.Atoi(s); err != nil {
			fmt.Println("not a number")
		}
		if m, err := strconv.Atoi(s); err != nil {
			fmt.Println("read", err)
		} else {
			fmt.Println("read", m)
		}
	}
}
