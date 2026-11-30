package main

import (
	"strings"
	"testing"
)

func TestCompoundAssignThroughSliceElementPointerBorrowsTheElement(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func main() {
	ints := []int{2, 0}
	q := &ints[1]
	*q += 5
	*q++
	fmt.Println(ints)
}
`)
	for _, want := range []string{
		"let mut guard = q.as_ref().unwrap().borrow_mut(); *guard = Some(guard.as_ref().unwrap() + __rhs);",
		"let mut guard = q.as_ref().unwrap().borrow_mut(); *guard = Some(guard.as_ref().unwrap() + 1);",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("missing %q:\n%s", want, rust)
		}
	}
}

func TestGoroutineSliceElementPointerLocks(t *testing.T) {
	previous := globalConcurrencyDetector
	detector := NewConcurrencyDetector()
	detector.hasGoroutines = true
	SetConcurrencyDetector(detector)
	t.Cleanup(func() { SetConcurrencyDetector(previous) })
	var out strings.Builder
	generateSliceElemPtrHelper(&out)
	if !strings.Contains(out.String(), "pub fn lock(&self) -> Result<GoSliceElemMutRef<T>, std::convert::Infallible> {") {
		t.Fatalf("a goroutine's slice element pointer is locked as a cell is:\n%s", out.String())
	}
}
