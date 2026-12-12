// A switch compares its tag and a case as == does, in the type one is
// assignable to: a chan T and a <-chan T compare as <-chan T (Go's
// test/fixedbugs/issue67190.go), a *int and a named *int as the named.
package main

import "fmt"

type P *int

func main() {
	ch1 := make(chan struct{})
	var ch2 <-chan struct{} = ch1
	other := make(chan struct{})

	switch ch1 {
	case other:
		fmt.Println("other")
	case ch2:
		fmt.Println("narrow case")
	}
	switch ch2 {
	case ch1:
		fmt.Println("narrow switch")
	}
	fmt.Println(ch1 == ch2, ch2 == other)

	n := 3
	var p P = &n
	switch &n {
	case p:
		fmt.Println("named pointer case")
	}
}
