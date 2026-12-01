package main

import (
	"strings"
	"testing"
)

// A struct's slice field that holds nil is a cell that holds nothing. It
// prints as [], so the printer checks the cell before it reads the slice out
// of it (#466).
func TestNilSliceFieldPrintsEmpty(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Item struct{ N int }

type Task struct {
	Tags  []string
	Ptrs  []*Item
	Body  []byte
	Names [2]string
}

func get() Task { return Task{} }

func main() {
	var a Task
	ts := []Task{{}}
	fmt.Println(a.Tags, a.Ptrs, ts[0].Tags, a.Names, get().Tags)
	fmt.Printf("%x|%s\n", a.Body, a.Body)
	fmt.Println(string(a.Body))
}
`)
	for _, want := range []string{
		`{ let __slice_field = (*a.borrow().as_ref().unwrap()).tags.clone(); if __slice_field.borrow().is_none() { "[]".to_string() } else { format!("{}", format_slice_values(&`,
		`{ let __slice_field = (*a.borrow().as_ref().unwrap()).ptrs.clone(); if __slice_field.borrow().is_none() { "[]".to_string() } else { format!("{}", format_slice_wrapped_values(&`,
		`go_format_hex_bytes(&{ let __slice_holder = (*a.borrow().as_ref().unwrap()).body.clone(); let __slice_guard = __slice_holder.borrow(); (__slice_guard.as_ref().cloned().unwrap_or_default()) }, false)`,
	} {
		if !strings.Contains(rust, want) {
			t.Errorf("missing %q in:\n%s", want, rust)
		}
	}
	if got := strings.Count(rust, "let __slice_field = "); got != 3 {
		// a.Tags, a.Ptrs and ts[0].Tags: an array is never nil, and the
		// call would run twice.
		t.Errorf("got %d checked slice fields, want 3:\n%s", got, rust)
	}
	if strings.Contains(rust, "names.clone(); if") {
		t.Errorf("an array field is never nil:\n%s", rust)
	}
}
