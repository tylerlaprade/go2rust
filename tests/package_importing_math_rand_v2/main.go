// A package of the program imports math/rand/v2, whose path ends in v2 while
// the package is named rand: the package's calls name it rand.
package main

import (
	"fmt"

	"example.com/pkgname/dice"
)

func main() {
	r := dice.Seeded(7)
	var rolls []int
	for i := 0; i < 8; i++ {
		rolls = append(rolls, dice.Roll(r, 6))
	}
	fmt.Println(rolls)
}
