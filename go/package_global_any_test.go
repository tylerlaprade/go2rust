package main

import (
	"strings"
	"testing"
)

// TestPackageGlobalAnyReadsThroughItsCell checks that a package-level any
// in a program without goroutines is used through its GoGlobal's cell, as
// a local any is, and that %T names it by its Rust name (#435).
func TestPackageGlobalAnyReadsThroughItsCell(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

var v any = "x"

func show(x any) { fmt.Println(x) }

func main() {
	show(v)
	s, ok := v.(string)
	fmt.Printf("%s %v %T\n", s, ok, v)
}
`)
	if !strings.Contains(rust, "go_any_handle_copy(&v_1.address())") {
		t.Fatalf("show(v) should copy the global's cell:\n%s", rust)
	}
	if strings.Contains(rust, "v_1.clone()") {
		t.Fatalf("the global should not be cloned through GoGlobal::clone:\n%s", rust)
	}
	if !strings.Contains(rust, "match v_1.address().borrow().as_ref()") {
		t.Fatalf("%%T should read the global's cell:\n%s", rust)
	}
}
