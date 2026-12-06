// []Row{r1, r2} of a defined slice type shares each row, with goroutines.
package main

import (
	"fmt"
	"sync"
)

type Row []int

func main() {
	r1 := Row{1, 2}
	r2 := Row{3, 4}
	rows := []Row{r1, r2}
	var wg sync.WaitGroup
	for i := range rows {
		wg.Add(1)
		go func(i int) {
			defer wg.Done()
			rows[i][0] *= 10
		}(i)
	}
	wg.Wait()
	fmt.Println(rows, r1, r2)
}
