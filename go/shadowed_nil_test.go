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

func TestShadowedNilNameSkipsTheProgramsNames(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func pair() (int, int) {
	`+shadowedNilName+` := 1
	nil := 2
	return `+shadowedNilName+`, nil
}

func main() {
	fmt.Println(pair())
}
`)
	if !strings.Contains(rust, "let mut "+shadowedNilName+"_ ") {
		t.Fatalf("the binding named nil should take a name the program doesn't use:\n%s", rust)
	}
}

func TestTypeSwitchVariableNamedNilIsRenamed(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func kind(x any) string {
	switch nil := x.(type) {
	case int:
		return fmt.Sprint(nil + 1)
	default:
		return fmt.Sprint(nil)
	}
}

func main() {
	fmt.Println(kind(4))
}
`)
	if strings.Contains(rust, "let None") || strings.Contains(rust, "let mut None") || !strings.Contains(rust, shadowedNilName) {
		t.Fatalf("the type switch's variable named nil should take another name:\n%s", rust)
	}
}
