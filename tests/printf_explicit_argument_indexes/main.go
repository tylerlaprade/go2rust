package main

import "fmt"

// A format may name the argument a verb takes, %[2]d, and the width or the
// precision too, %[1]*d. A format that reorders its arguments reports no
// unused ones, and an index outside the arguments prints %!d(BADINDEX).

type Point struct{ X, Y int }

func main() {
	fmt.Printf("%[2]d %[1]d %[2]d\n", 1, 2)
	fmt.Printf("%[1]s=%[1]q %d%%\n", "x", 50)
	fmt.Printf("%[3]*.[2]*[1]f|\n", 12.0, 2, 6)
	fmt.Printf("%[1]v %[1]T %+[1]v\n", Point{1, 2})
	fmt.Printf("%d %d %[1]d %d\n", 10, 20)
	fmt.Printf("%[5]d|%[0]d|%[x]d\n", 1, 2)
	s := fmt.Sprintf("%[2]s-%[1]s", "a", "b")
	err := fmt.Errorf("%[2]s: %[1]w", fmt.Errorf("inner"), "outer")
	fmt.Println(s, err)
}
