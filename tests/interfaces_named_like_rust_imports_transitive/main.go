// A Display interface reached only through factory, from a package whose
// path has capitals: its trait is Display_ in every crate.
package main

import (
	"fmt"

	"example.com/ifaceRenamed/factory"
)

func main() {
	x := factory.New()
	y := factory.Other()
	fmt.Println(x == x, x == y, x.Show())
	fmt.Println(x)
}
