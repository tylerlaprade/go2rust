package main

import (
	"strings"
	"testing"
)

// type twin (pair) declares twin as type twin pair does (#574).
func TestParenthesizedTypeDeclarationIsItsType(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

type pair = [2]string

type twin (pair)

func main() {
	t := twin{"a", "b"}
	_ = t
}
`)
	if strings.Contains(rust, "Unhandled type") || !strings.Contains(rust, "pub struct twin(pub pair);") {
		t.Fatalf("twin should be declared as pair:\n%s", rust)
	}
}
