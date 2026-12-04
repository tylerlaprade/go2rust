package main

import (
	"strings"
	"testing"
)

// %v of a float formats as Go's %g with the shortest digits, through
// go_float_string, in a format Rust's format! writes: 1e+06, not Rust's
// 1000000 (#366).
func TestPrintfVOfFloatUsesGoFloatString(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func main() {
	var f float64 = 1e6
	var g float32 = 0.5
	fmt.Printf("%v %v %d\n", f, g, 3)
	fmt.Println(fmt.Sprintf("%.2f", f))
}
`)
	for _, want := range []string{
		"{ let __text = go_float_string((",
		") as f64, false); __text }",
		") as f64, true); __text }",
		"{:.2}",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("expected %q in:\n%s", want, rust)
		}
	}
}
