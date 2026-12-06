// A default clause before the cases with fallthrough, in goroutines: the
// default runs only when no case matches.
package main

import (
	"fmt"
	"regexp"
	"sync"
)

func grade(score int) string {
	out := ""
	switch {
	default:
		out += "F"
		fallthrough
	case score >= 90:
		out += "+"
	case score >= 70:
		out += "C"
	}
	return out
}

func main() {
	scores := []int{95, 75, 40}
	results := make([]string, len(scores))
	var wg sync.WaitGroup
	for i, s := range scores {
		wg.Add(1)
		go func(i, s int) {
			defer wg.Done()
			results[i] = grade(s)
		}(i, s)
	}
	wg.Wait()
	fmt.Println(results)
	matches := make(chan string)
	go func() {
		matches <- regexp.MustCompile(`\x41\t[0-9]+\n`).FindString("zA\t42\n")
	}()
	fmt.Printf("%q\n", <-matches)
}
