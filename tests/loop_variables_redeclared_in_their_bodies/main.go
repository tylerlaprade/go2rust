// A loop body that redeclares the loop's variable, i := i in
// for i := 0; i < n; i++, as code written before Go 1.22 does for its
// closures: the post statement still increments the loop's i, after a
// continue too and after a labeled continue from an inner loop.
package main

import "fmt"

func main() {
	var fns []func() int
	for i := 0; i < 3; i++ {
		i := i
		fns = append(fns, func() int { return i * 10 })
	}
	for _, f := range fns {
		fmt.Print(f(), " ")
	}
	fmt.Println()

	var odd []int
	for i := 0; i < 6; i++ {
		i := i
		if i%2 == 0 {
			continue
		}
		i *= 100
		odd = append(odd, i)
	}
	fmt.Println(odd)

	count := 0
outer:
	for i := 0; i < 3; i++ {
		i := i + 10
		for j := 0; j < 3; j++ {
			if j == 1 {
				continue outer
			}
			count += i
		}
	}
	fmt.Println(count)

	for n, step := 1, 1; n < 20; n, step = n+step, step*2 {
		n := n
		fmt.Print(n, ":", step, " ")
	}
	fmt.Println()
}
