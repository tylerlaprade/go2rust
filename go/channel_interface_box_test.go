package main

import (
	"strings"
	"testing"
)

// An interface holding a package-level channel holds the channel, not the
// variable's cell; a method's interface parameter takes a channel boxed; and
// two interfaces holding channels compare the channels.
func TestChannelsHeldInInterfaces(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

var events = make(chan string, 1)

type registry struct{ subscribers []any }

func (r *registry) has(v any) bool {
	for _, s := range r.subscribers {
		if s == v {
			return true
		}
	}
	return false
}

func main() {
	local := make(chan int)
	r := &registry{subscribers: []any{events, local}}
	fmt.Println(r.has(events), r.has(local))
}
`)
	for _, want := range []string{
		"Box::new({ let __channel = events.",
		"Box::new(local.clone()) as Box<dyn Any",
		"if let Some(v) = left.downcast_ref::<GoChannel<String>>()",
		"if let Some(v) = left.downcast_ref::<GoChannel<i64>>()",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("expected %q in:\n%s", want, rust)
		}
	}
}
