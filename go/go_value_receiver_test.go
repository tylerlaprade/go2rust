package main

import (
	"strings"
	"testing"
)

// go x.M() of a value method copies the struct x, its fields' cells too,
// when the go statement runs, as defer x.M() does.
func TestGoValueMethodCopiesItsReceiver(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type S struct{ i int }

func (s S) Show(done chan bool) { fmt.Println(s.i); done <- true }

func main() {
	done := make(chan bool)
	s := S{1}
	go s.Show(done)
	s.i = 2
	<-done
}
`)
	want := "let s_thread = { let __defer_receiver = (*s.borrow()).as_ref().map(|__value| __value.__go_value_clone());"
	if !strings.Contains(rust, want) {
		t.Fatalf("expected %q in:\n%s", want, rust)
	}
}
