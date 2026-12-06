// The results of a func value from sync.OnceValues are each call's own:
// assigning them to variables, or a variable that holds one, does not
// change what the next call returns.
package main

import (
	"errors"
	"fmt"
	"sync"
)

func load() (int, error) {
	fmt.Println("loading")
	return 0, errors.New("not found")
}

func main() {
	get := sync.OnceValues(load)
	var err error
	_, err = get()
	fmt.Println(err)
	_, err = get()
	fmt.Println(err)

	n, err2 := get()
	err2 = nil
	fmt.Println(n, err2)
	_, err3 := get()
	fmt.Println(err3)
}
