package main

import (
	"strings"
	"testing"
)

// A function that catches a panic keeps aside the panic its caller is
// handling, and hands it back when its own is recovered.
func TestCatchKeepsTheCallersPanic(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func cleanup() {
	defer func() { fmt.Println(recover()) }()
	panic("cleanup failed")
}

func main() {
	defer func() { fmt.Println(recover()) }()
	defer cleanup()
	panic("work failed")
}
`)
	for _, want := range []string{
		"let __go_outer_panic = go_take_panic_payload();\n",
		"go_resume_unrecovered_panic(__go_outer_panic);",
		"fn go_resume_unrecovered_panic(__outer: Option<Box<dyn Any + Send>>) {",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("expected %q in:\n%s", want, rust)
		}
	}
}
