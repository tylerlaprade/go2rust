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

// The types written in parentheses inside a declared type are the types
// without them: type failures [](error) is type failures []error. An
// array's length keeps its parentheses, which group a constant expression.
func TestParenthesizedTypesInsideADeclarationAreTheirTypes(t *testing.T) {
	const program = `package main

type failures %s

type holder struct {
	err  %s
	vals [(1 + 1) * 2]int
}

func main() {
	_ = failures{nil}
	_ = holder{}
}
`
	paren := transpileTypedRegression(t, strings.NewReplacer("%s", "(error)").Replace(strings.Replace(program, "failures %s", "failures [](error)", 1)))
	bare := transpileTypedRegression(t, strings.NewReplacer("%s", "error").Replace(strings.Replace(program, "failures %s", "failures []error", 1)))
	if paren != bare {
		t.Fatalf("parenthesized element and field types should translate as the bare ones:\n%s\n---\n%s", paren, bare)
	}
}
