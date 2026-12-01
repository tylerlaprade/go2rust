// %+v prints the field names of a struct another package defines, held in
// an interface or printed directly, though that package never uses %+v
// itself (#330).
package main

import (
	"fmt"

	"example.com/plusvacross/dep"
)

func main() {
	v := dep.Make()
	fmt.Printf("%+v %v\n", v, v)
	b := dep.MakeBox()
	fmt.Printf("%+v\n", b)
}
