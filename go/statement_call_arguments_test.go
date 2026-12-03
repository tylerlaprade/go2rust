package main

import (
	"strings"
	"testing"
)

// The arguments of a deferred call, and of a go statement's call, are
// evaluated at the statement: an argument that reads a field, an element
// or a call's result is declared before it, and the call reads that.
func TestDeferAndGoEvaluateCallArgumentsAtTheStatement(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Counter struct{ n int }

func (c Counter) Value() int { return c.n }

func show(v int, x int) { fmt.Println(v, x) }

type holder struct{ ch chan int }

func drain(h *holder) {
	defer close(h.ch)
}

func main() {
	counters := []Counter{{1}}
	xs := []int{10}
	defer fmt.Println("deferred", counters[0].Value(), xs[0], len(xs))
	go show(counters[0].n, 5)
	counters[0].n = 100
}
`)
	for _, want := range []string{
		"let mut __go_call_arg_1 = (*counters.borrow().as_ref().unwrap())[(0) as usize].clone().value();",
		"let mut __go_call_arg_2 = Rc::new(RefCell::new(Some((*xs.borrow().as_ref().unwrap())[(0) as usize].clone())));",
		"let mut __go_call_arg_3 = ",
		"let mut __go_call_arg_4 = ",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
	// A constant is the same value whenever it is read, and a channel is
	// the same channel.
	if strings.Contains(rust, "__go_call_arg_5") {
		t.Fatalf("the constant argument should not be hoisted:\n%s", rust)
	}
	drain := rust[strings.Index(rust, "fn drain("):]
	drain = drain[:strings.Index(drain, "\n}")]
	if strings.Contains(drain, "__go_call_arg") {
		t.Fatalf("close(h.ch) should not hoist the channel:\n%s", drain)
	}
}
