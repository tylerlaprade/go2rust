package main

import (
	"strings"
	"testing"
)

// errors.As with an interface target isn't lowered yet (#628): the panic
// it writes has errors.As's type, so the program builds.
func TestErrorsAsInterfaceTargetPanicsWithAType(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import (
	"errors"
	"fmt"
)

type temporary interface{ Temporary() bool }

func main() {
	var t temporary
	ok := errors.As(errors.New("x"), &t)
	fmt.Println(ok)
}
`)
	want := `{ let __as_unsupported: bool = panic!("go2rust: errors.As with an interface target is not supported"); __as_unsupported }`
	if !strings.Contains(rust, want) {
		t.Fatalf("missing %q:\n%s", want, rust)
	}
}
