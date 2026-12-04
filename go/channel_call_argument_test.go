package main

import (
	"strings"
	"testing"
)

// A channel read out of a slice, a range over one, or a map entry is passed
// to a chan parameter as the bare channel, and a map range binds the
// channel in the entry's cell (#637).
func TestChannelArgumentsFromCollections(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func take(c <-chan int) int { return <-c }

func all(cs ...<-chan int) int {
	sum := 0
	for _, c := range cs {
		sum += <-c
	}
	return sum
}

func main() {
	cs := []chan int{make(chan int, 2), make(chan int, 2)}
	cs[0] <- 1
	cs[0] <- 2
	cs[1] <- 3
	for _, c := range cs[:1] {
		fmt.Println(take(c), all(c))
	}
	fmt.Println(take(cs[1]))
	m := map[string]chan int{"a": make(chan int, 1)}
	for k, c := range m {
		c <- 4
		fmt.Println(k, take(c))
	}
}
`)
	for _, want := range []string{
		"take((*c).clone())",
		"vec![(*c).clone()]",
		"take((*cs.borrow().as_ref().unwrap())[(1) as usize].clone())",
		"let c = { let __channel = c.borrow().as_ref().cloned().unwrap_or_default(); __channel };",
		"take(c.clone())",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("expected %q in:\n%s", want, rust)
		}
	}
	if strings.Contains(rust, "Some((*c).clone())") {
		t.Fatalf("a range channel is wrapped in a cell:\n%s", rust)
	}
}
