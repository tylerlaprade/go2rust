// An [N]any held in an interface value prints as fmt prints the array,
// copies element by element, and equals another when its elements do, nil
// elements included (#616). The goroutine makes the program use thread-safe
// cells.
package main

import "fmt"

func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done
	var x any = [2]any{1, "a"}
	y := x
	z := any([2]any{1, "b"})
	fmt.Println(x, y, x == y, x == z)
	var n any = [3]any{nil, 2.5, [2]any{true, nil}}
	fmt.Println(n, n == n)
	fmt.Printf("%v %T\n", x, x)
	vals := []any{x, [2]any{3, 4}}
	copied := append([]any(nil), vals...)
	fmt.Println(copied, len(copied))
	m := map[string]any{"k": x}
	fmt.Println(m)
}
