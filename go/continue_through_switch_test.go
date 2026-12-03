package main

import (
	"strings"
	"testing"
)

// A switch with a break before its case's end is a Rust loop, a labeled
// switch a labeled block, and a select a loop: a bare continue of the Go
// loop inside one names the loop, which gets a label of its own if the
// source gives it none.
func TestContinueInsideASwitchLoopNamesTheGoLoop(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func main() {
	n := 0
	for i := 0; i < 4; i++ {
		switch {
		case i == 1:
			continue
		case i == 2:
			if n > 0 {
				break
			}
			n++
		}
		n += 10
	}
lines:
	for _, x := range []int{1, 2} {
	sw:
		switch {
		case x == 1:
			if n > 100 {
				break sw
			}
			continue
		}
		n++
		if n < 0 {
			continue lines
		}
	}
	for i := 0; i < 2; i++ {
		if i == 0 {
			continue
		}
		n++
	}
	fmt.Println(n)
}
`)
	for _, want := range []string{
		"'__go_loop_1: while",
		"+ 1); }; continue '__go_loop_1",
		"'lines: for",
		"continue 'lines",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
	// A loop whose continue sits in no Rust loop or block keeps the bare
	// continue.
	if strings.Count(rust, "'__go_loop_") != 2 || !strings.Contains(rust, "+ 1); }; continue\n") {
		t.Fatalf("only the first loop needs a label:\n%s", rust)
	}
}
