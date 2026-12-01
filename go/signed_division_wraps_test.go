package main

import (
	"strings"
	"testing"
)

func TestSignedDivisionWraps(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func main() {
	a, b := int64(-9223372036854775808), int64(-1)
	fmt.Println(a/b, a%b, a/2, a%3)
	a /= b
	fmt.Println(a)
}
`)
	for _, want := range []string{"i64::wrapping_div(", "i64::wrapping_rem("} {
		if !strings.Contains(rust, want) {
			t.Fatalf("a signed division by a variable should wrap with %s:\n%s", want, rust)
		}
	}
	if strings.Count(rust, "i64::wrapping_div(") != 2 || strings.Count(rust, "i64::wrapping_rem(") != 1 {
		t.Fatalf("a division by a constant other than -1 should keep the operator:\n%s", rust)
	}
}

func TestDefinedSignedIntegerDivisionWraps(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Count int

func main() {
	c := Count(-9223372036854775808)
	fmt.Println(c/Count(-1), c%Count(-1))
}
`)
	if !strings.Contains(rust, "i64::wrapping_div(") || !strings.Contains(rust, "i64::wrapping_rem(") {
		t.Fatalf("a defined signed integer's division should wrap:\n%s", rust)
	}
}

func TestUnsignedDivisionKeepsTheOperator(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func main() {
	a, b := uint64(10), uint64(3)
	fmt.Println(a/b, a%b)
}
`)
	if strings.Contains(rust, "wrapping_div") || strings.Contains(rust, "wrapping_rem") {
		t.Fatalf("an unsigned division cannot overflow and keeps the operator:\n%s", rust)
	}
}
