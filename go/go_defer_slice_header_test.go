package main

import (
	"strings"
	"testing"
)

// go f(batch) and defer f(batch) pass a copy of the slice's header, taken
// when the statement runs, so a later batch = nil leaves the call's batch as
// it was. A goroutine literal that uses the slice shares the variable.
func TestGoAndDeferCopySliceArgumentHeaders(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func use(xs []int) { fmt.Println(xs) }

func main() {
	batch := []int{1}
	done := make(chan bool)
	go func() { use(batch); done <- true }()
	<-done
	go use(batch)
	defer use(batch)
	defer func(w []int) { fmt.Println(w) }(batch)
	batch = nil
}
`)
	// The regression harness writes the program without goroutine cells.
	copyOfBatch := "Rc::new(RefCell::new((*batch.borrow()).clone()));"
	for _, want := range []string{
		"let batch_thread = " + copyOfBatch,
		"let batch_defer_captured = " + copyOfBatch,
		"let __defer_arg_0 = " + copyOfBatch,
		"let batch_thread = batch.clone();",
	} {
		if !strings.Contains(rust, want) {
			t.Errorf("missing %q in:\n%s", want, rust)
		}
	}
}
