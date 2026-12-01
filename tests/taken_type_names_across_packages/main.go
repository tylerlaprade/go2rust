// A type named like a name the Rust code imports takes another name, the
// first one its package doesn't use: c's Duration is Duration____ beside c's
// type Duration_, variable Duration__ and a function's local type
// Duration___. main reaches them through b, without importing c, and names
// them as c does.
package main

import (
	"fmt"

	"example.com/takennames/b"
)

func main() {
	d := b.Get()
	var held any = d
	fmt.Println(d, held, b.Name())
	fmt.Printf("%v %T %T\n", d+1, d, b.Name())
	fmt.Println(b.Count())
}
