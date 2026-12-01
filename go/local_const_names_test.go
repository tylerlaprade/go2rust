package main

import (
	"regexp"
	"strings"
	"testing"
)

func TestLocalConstantNamedLikeAVariableIsRenamed(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func main() {
	var x any = 3
	if n, ok := x.(int); ok {
		fmt.Println(n, ok)
	}
	const n = 2
	fmt.Println(n * 3)
}
`)
	if !strings.Contains(rust, "const n_const: i64 = 2;") || regexp.MustCompile(`const n:`).MatchString(rust) {
		t.Fatalf("the constant n should be n_const beside the variable n:\n%s", rust)
	}
}

func TestLocalConstantWithAnUnusedNameKeepsIt(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func main() {
	const limit = 4
	fmt.Println(limit)
}
`)
	if !strings.Contains(rust, "const limit: i64 = 4;") {
		t.Fatalf("a constant no variable shares a name with keeps it:\n%s", rust)
	}
}
