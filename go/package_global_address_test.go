package main

import (
	"strings"
	"testing"
)

// TestPackageGlobalAddressIsItsHandle checks that &count, for a
// package-level variable kept in a GoGlobal, is the variable's own cell,
// and that a value argument still gets a cell of its own holding a copy,
// so f(items) keeps the slice header it was given when f sets items to nil
// (#421).
func TestPackageGlobalAddressIsItsHandle(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

var count int
var items = []int{1}

func f(x []int) {
	items = nil
	fmt.Println(len(x))
}

func main() {
	p := &count
	*p = 5
	f(items)
	fmt.Println(count)
}
`)
	if !strings.Contains(rust, ": GoGlobal<i64> = GoGlobal::new();") {
		t.Fatalf("count should be a GoGlobal:\n%s", rust)
	}
	if !strings.Contains(rust, "fn address(&'static self) -> std::rc::Rc<std::cell::RefCell<Option<T>>> {\n        self.handle().clone()") {
		t.Fatalf("GoGlobal's address should be the variable's handle:\n%s", rust)
	}
	if !strings.Contains(rust, "RefCell::new(self.borrow().clone()))") {
		t.Fatalf("GoGlobal's clone should copy the variable:\n%s", rust)
	}
	if !strings.Contains(rust, ".address()") {
		t.Fatalf("&count should be the variable's address:\n%s", rust)
	}
	if strings.Contains(rust, "items_1.address()") || strings.Contains(rust, "items.address()") {
		t.Fatalf("f(items) should pass a copy, not the variable's cell:\n%s", rust)
	}
}
