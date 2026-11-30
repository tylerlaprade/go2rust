// A local constant whose name a variable, parameter, range or type switch
// variable of the same function also has takes another name. Rust's const
// item is in scope across its whole block, where a pattern can't bind its
// name (#494).
package main

import "fmt"

func count(n int) int {
	const total = 3
	if n > 0 {
		total := n * total
		return total
	}
	return total
}

func scale(factor int) int {
	if factor < 0 {
		const factor = 1
		return factor
	}
	return factor * 2
}

// result's function literal is a function body of its own.
var result = func() int {
	const n = 2
	for _, n := range []int{1} {
		return n
	}
	return n
}()

func nConst() int { return 4 }

// constBesideFunction's constant n would be n_const, which is nConst's
// Rust name, so it takes another.
func constBesideFunction() int {
	n := 1
	fmt.Println(n)
	{
		const n = 2
		return n*10 + nConst()
	}
}

func main() {
	var x any = 3
	if n, ok := x.(int); ok {
		fmt.Println(n, ok)
	}
	const n = 2
	fmt.Println(n * 3)
	fmt.Println(count(0), count(4))
	fmt.Println(scale(-5), scale(5))
	for _, v := range []int{1, 2} {
		fmt.Println(v)
	}
	const v int64 = 7
	switch s := x.(type) {
	case int:
		fmt.Println(s + 1)
	}
	const s = "s"
	fmt.Println(v, s)
	fmt.Println(result)
	fmt.Println(constBesideFunction())
}
