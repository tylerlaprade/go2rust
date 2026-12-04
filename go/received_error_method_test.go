package main

import (
	"strings"
	"testing"
)

// (<-errc).Error() formats the error the channel holds (#641).
func TestErrorMethodOnReceivedError(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import (
	"errors"
	"fmt"
)

func main() {
	errc := make(chan error, 1)
	errc <- errors.New("x")
	fmt.Println((<-errc).Error())
}
`)
	want := `format!("{}", (errc.recv().unwrap_or_default()).as_ref().unwrap())`
	if !strings.Contains(rust, want) {
		t.Fatalf("expected %q in:\n%s", want, rust)
	}
}
