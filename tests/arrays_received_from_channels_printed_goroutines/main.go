// A goroutine sends arrays of structs, which main prints as it receives
// them.
package main

import "fmt"

type Cell struct{ Mark string }

func main() {
	rows := make(chan [2]Cell)
	go func() {
		for _, m := range []string{"x", "y"} {
			rows <- [2]Cell{{m}, {m + m}}
		}
		close(rows)
	}()
	fmt.Println(<-rows)
	fmt.Printf("%+v\n", <-rows)
}
