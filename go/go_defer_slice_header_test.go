package main

import (
	"strings"
	"testing"
)

// go f(batch) and defer f(batch) pass a copy of the slice's header, taken
// when the statement runs, so a later batch = nil leaves the call's batch as
// it was. A goroutine literal that uses the slice shares the variable.
func TestGoAndDeferCopySliceArgumentHeaders(t *testing.T) {
	// The copies are of GoSlice headers, which share their elements.
	t.Setenv("GO2RUST_GOSLICE", "1")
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

// A slice that a function literal among the arguments uses keeps its cell,
// as a closure does, in a deferred call too, while another argument that
// only reads the slice, len(s), leaves the slice's copy in place.
func TestSliceUsedByArgumentLiteralKeepsItsVariable(t *testing.T) {
	t.Setenv("GO2RUST_GOSLICE", "1")
	rust := transpileTypedRegression(t, `package main

import "fmt"

func invoke(f func()) { f() }

func report(xs []int, n int) { fmt.Println(xs, n) }

func main() {
	xs := []int{1, 2}
	defer invoke(func() { fmt.Println(xs) })
	ys := []int{3}
	defer report(ys, len(ys))
	xs = nil
	ys = nil
}
`)
	for _, want := range []string{
		"let xs_defer_captured = xs.clone();",
		"let ys_defer_captured = Rc::new(RefCell::new((*ys.borrow()).clone()));",
	} {
		if !strings.Contains(rust, want) {
			t.Errorf("missing %q in:\n%s", want, rust)
		}
	}
}
