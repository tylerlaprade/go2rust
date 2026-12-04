package main

import (
	"strings"
	"testing"
)

// pt.M() for a package-level pointer pt and a value method of a defined
// integer type reads the value through the pointer the global's cell holds.
func TestPackagePointerNamedIntegerValueMethodCall(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type T int64

func (t T) M() int64 { return int64(t) }

var t = T(5)
var pt = &t

func main() {
	fmt.Println(pt.M())
}
`)
	want := "T::m(&{ let __recv_value = (*{ let __global_ptr = "
	if !strings.Contains(rust, want) {
		t.Fatalf("expected %q in:\n%s", want, rust)
	}
}
