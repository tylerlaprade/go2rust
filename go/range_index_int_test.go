package main

import (
	"strings"
	"testing"
)

// The index of a range over a slice is a Go int. The loop counts in usize,
// and the body binds the index as an int, so x := i, var x int = i and
// ch <- i all have the int Go gives them.
func TestRangeIndexIsBoundAsAnInt(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func main() {
	words := []string{"a", "b"}
	ch := make(chan int, 2)
	out := make([]int, 2)
	for i, w := range words {
		at := i
		var n int = i
		out[i] = at*10 + n + len(w)
		ch <- i
	}
	fmt.Println(out, <-ch, <-ch)
}
`)
	if !strings.Contains(rust, "for (__range_index, w) in") {
		t.Fatalf("the loop should count in its own index:\n%s", rust)
	}
	if !strings.Contains(rust, "let i = __range_index as i64;") {
		t.Fatalf("the body should bind i as an int:\n%s", rust)
	}
}
