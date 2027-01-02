package main

import "fmt"

// An index below zero panics with Go's message, which names the index and
// not the length: index out of range [-1]. The fix is in a helper every
// program has, so it waits for the runtime crate of #633.

func at(xs []int, i int) (v int, err error) {
	defer func() {
		if r := recover(); r != nil {
			err = fmt.Errorf("%v", r)
		}
	}()
	return xs[i], nil
}

func top(stack []string) (s string, msg string) {
	defer func() {
		if r := recover(); r != nil {
			msg = fmt.Sprint(r)
		}
	}()
	return stack[len(stack)-1], ""
}

func main() {
	xs := []int{10, 20, 30}
	for _, i := range []int{1, -1, 3, -7} {
		v, err := at(xs, i)
		fmt.Println(v, err)
	}
	fmt.Println(top([]string{}))
	fmt.Println(top([]string{"a"}))
	var arr [4]byte
	k := -2
	func() {
		defer func() { fmt.Println(recover()) }()
		arr[k+1] = 1
	}()
}
