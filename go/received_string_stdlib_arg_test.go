package main

import (
	"strings"
	"testing"
)

// A channel holds its strings bare: fmt.Sscan(<-ch, &v) and
// strings.ToUpper(<-ch) read the received String itself. They read it as a
// cell, and didn't build.
func TestReceivedStringIsPassedBareToStdlib(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import (
	"fmt"
	"strings"
)

func main() {
	ch := make(chan string, 2)
	ch <- "7"
	ch <- "go"
	var v int
	fmt.Sscan(<-ch, &v)
	fmt.Println(v, strings.ToUpper(<-ch))
}
`)
	if strings.Contains(rust, "recv().unwrap_or_default().borrow()") || strings.Contains(rust, "recv().unwrap_or_default().lock()") {
		t.Fatalf("a received string should not be read as a cell:\n%s", rust)
	}
}
