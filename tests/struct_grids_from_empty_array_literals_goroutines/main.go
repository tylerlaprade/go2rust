// A goroutine that fills a grid made by an empty literal of an array of
// arrays of structs.
package main

import "fmt"

type Cell struct{ Mark string }

func main() {
	done := make(chan [2][2]Cell)
	go func() {
		grid := [2][2]Cell{}
		grid[0][1].Mark = "O"
		done <- grid
	}()
	grid := <-done
	fmt.Printf("%+v\n", grid)
}
