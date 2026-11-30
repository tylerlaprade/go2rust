package main

import (
	"strings"
	"testing"
)

// A []error holds each error in a cell of its own, which holds nothing for a
// nil error, so it prints through format_slice_wrapped_stringer, as a slice
// of the program's interfaces does: [a <nil>] (#468).
func TestErrorSlicePrintsEachError(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import (
	"errors"
	"fmt"
)

type Report struct{ Errs []error }

func main() {
	errs := []error{errors.New("a"), nil}
	fmt.Println(errs)
	fmt.Println(Report{errs})
}
`)
	for _, want := range []string{
		"format_slice_wrapped_stringer(&errs)",
		"format_slice_wrapped_stringer(&self.errs)",
	} {
		if !strings.Contains(rust, want) {
			t.Errorf("missing %q in:\n%s", want, rust)
		}
	}
	if strings.Contains(rust, "format_slice(&errs)") || strings.Contains(rust, "format_slice(&self.errs)") {
		t.Errorf("an error's cell has no Display:\n%s", rust)
	}
}
