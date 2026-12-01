package main

import (
	"fmt"

	"example.com/casefields/lib"
)

// A promoted field reached through another package's unexported embedded
// field, inner beside Inner, uses that package's name for it (#387).
func main() {
	p := lib.New(3, 4)
	p.Value = 5
	fmt.Println(p.Value, p.Inner)
}
