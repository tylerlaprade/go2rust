package main

import (
	"strings"
	"testing"
)

func TestVariableNamedNilIsNotNone(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func isNil(p *int) bool { return p == nil }

func main() {
	nil := 42
	fmt.Println(nil, isNil(&nil))
}
`)
	if strings.Contains(rust, "let mut None") || !strings.Contains(rust, "let mut "+shadowedNilName) || !strings.Contains(rust, "is_none()") {
		t.Fatalf("the variable named nil should take another name:\n%s", rust)
	}
}
