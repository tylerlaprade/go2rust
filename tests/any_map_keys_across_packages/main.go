// A key another package boxed into an interface keys a map[any] by its
// value, though this package never boxes a value of that type (#440).
package main

import (
	"fmt"

	"example.com/anymapkeys/lib"
)

func main() {
	k := lib.Key()
	p := lib.Pair()
	m := map[any]int{k: 7}
	m[p] = 8
	m[lib.Key()]++
	fmt.Println(m[k], m[p], m[lib.Pair()], len(m))
}
