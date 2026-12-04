package main

import (
	"strings"
	"testing"
)

// A named result of a channel type, defined or not, is a bare channel, nil
// until the function assigns it.
func TestNamedChannelResultsStartNil(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Stream chan int

func a() (in chan int) { return }

func b() (out Stream) { return }

func main() {
	fmt.Println(a() == nil, b() == nil)
}
`)
	for _, want := range []string{
		"let mut r#in: GoChannel<i64> = GoChannel::<i64>::default();",
		"let mut out: Stream = Stream::default();",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("expected %q in:\n%s", want, rust)
		}
	}
}
