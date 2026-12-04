package main

import (
	"strings"
	"testing"
)

// A constant computed with len is written as the value the type checker
// gives it, and *s = c and *s = h for a defined integer receiver store a
// new value of the type (#643).
func TestBuiltinConstantsAndDefinedIntegerReceiverStores(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

const (
	magic      = "chk\x01"
	headerSize = len(magic) + 4
	offset32   = 2166136261
)

type sum32 uint32

func (s *sum32) Reset() { *s = offset32 }

func (s *sum32) Add(n uint32) {
	h := *s
	h += sum32(n)
	*s = h
}

func main() {
	var s sum32
	s.Reset()
	s.Add(1)
	fmt.Println(headerSize, uint32(s))
}
`)
	for _, want := range []string{
		"const HEADER_SIZE: i64 = 8;",
		"let new_val = sum32(Rc::new(RefCell::new(Some(OFFSET32 as u32))));",
		"let new_val = (*h.borrow().as_ref().unwrap()).clone();",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("expected %q in:\n%s", want, rust)
		}
	}
}
