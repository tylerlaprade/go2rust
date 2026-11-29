package main

import (
	"strings"
	"testing"
)

// TestPackageGlobalCloneIsItsHandle checks that GoGlobal keeps the
// variable's cell, so &count, written as count.clone(), is a handle to the
// variable and not a cell of its own holding a copy (#421).
func TestPackageGlobalCloneIsItsHandle(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

var count int

func main() {
	p := &count
	*p = 5
	fmt.Println(count)
}
`)
	if !strings.Contains(rust, ": GoGlobal<i64> = GoGlobal::new();") {
		t.Fatalf("count should be a GoGlobal:\n%s", rust)
	}
	if !strings.Contains(rust, "fn clone(&'static self) -> std::rc::Rc<std::cell::RefCell<Option<T>>> {\n        self.handle().clone()") {
		t.Fatalf("GoGlobal's clone should be the variable's handle:\n%s", rust)
	}
	if strings.Contains(rust, "RefCell::new(self.borrow().clone())") {
		t.Fatalf("GoGlobal's clone still copies the variable:\n%s", rust)
	}
}
