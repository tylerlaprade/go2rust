package main

import (
	"strings"
	"testing"
)

// ch <- c for a package-level constant sends the constant's value.
func TestChannelSendOfPackageConstant(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

const msg = "hi"
const limit = 3

func main() {
	c := make(chan string, 1)
	n := make(chan int, 1)
	c <- msg
	n <- limit
	fmt.Println(<-c, <-n)
}
`)
	for _, want := range []string{
		"let __send_value = MSG.to_string();",
		"let __send_value = LIMIT;",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("expected %q in:\n%s", want, rust)
		}
	}
}
