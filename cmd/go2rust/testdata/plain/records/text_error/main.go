package main

import "fmt"

type readError string

func (e readError) Error() string { return string(e) }

func (e readError) Is(target error) bool { return e == target }

const errEmpty = readError("nothing to read")

const errShort readError = "too short"

func check(n int) error {
	if n == 0 {
		return errEmpty
	}
	if n < 3 {
		return errShort
	}
	return nil
}

func measure(n int) (int, error) {
	err := check(n)
	if err != nil {
		return -1, err
	}
	return n * 2, nil
}

func same(a, b error) bool { return a == b }

func main() {
	for _, n := range []int{0, 2, 5} {
		size, err := measure(n)
		if err != nil {
			fmt.Println("failed:", err)
		}
		fmt.Println(size, err == errEmpty, err != errShort, errEmpty.Is(err), errShort.Is(err))
	}
	var none error
	fmt.Println(none, none == errEmpty, none == nil, same(none, nil))
	fmt.Println(same(check(0), check(0)), same(check(0), check(1)), string(errEmpty), errShort == "too short")
	var last error = readError("the end")
	fmt.Printf("%v\n", last)
	for _, end := range []readError{errEmpty, errShort} {
		fmt.Println("<"+string(end)+">", string(end) == "", string(end) != "too short", string(end))
	}
	last = nil
	fmt.Println(last)
}
