// A deferred call that panics while a panic runs its defers interrupts
// it, and Go prints both, the first marked [recovered] when a deferred
// call had recovered it before panicking.
package main

import "fmt"

func main() {
	defer func() {
		r := recover()
		fmt.Println("recovered", r)
		panic(fmt.Sprintf("second, after %v", r))
	}()
	defer func() {
		panic("first")
	}()
	panic("zeroth")
}
