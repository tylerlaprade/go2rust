package main

import (
	"errors"
	"fmt"
	"sync"
)

type Code int

func (c Code) Error() string { return fmt.Sprint("code ", int(c)) }

type Pair struct{ A, B int }

func (p Pair) Error() string { return fmt.Sprint("pair ", p.A, p.B) }

func main() {
	var a error = Code(1)
	var b error = Code(1)
	var c error = Code(2)
	fmt.Println(a == b, a == c, a != c)
	var pe error = Pair{1, 2}
	fmt.Println(pe == Pair{1, 2}, pe == error(Pair{1, 2}), pe == b)
	var wg sync.WaitGroup
	results := make([]bool, 2)
	for i := 0; i < 2; i++ {
		wg.Add(1)
		go func(i int) {
			defer wg.Done()
			results[i] = errors.Is(fmt.Errorf("w: %w", Code(i)), Code(1))
		}(i)
	}
	wg.Wait()
	fmt.Println(results)
}
