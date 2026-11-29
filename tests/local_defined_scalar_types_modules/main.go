// A defined basic type declared in a function of any file is the newtype a
// package-level one is, declared with its basic type when it is spelled
// with a local alias or in parentheses.
package main

import "fmt"

func main() {
	type Base = int
	type Count Base
	type Name (string)
	var c Count = 3
	var n Name = "ann"
	var x any = c
	fmt.Printf("%v %T %v %T %v\n", c+1, x, n, n, len(n))
	report()
}
