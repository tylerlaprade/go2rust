package main

import (
	"strings"
	"testing"
)

// []byte(s[i:j]) and []rune(s[i:j]) convert the substring, not the cell a
// slice expression is otherwise written into (#639).
func TestSubstringByteAndRuneConversions(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func main() {
	s := "hello, world"
	b := []byte(s[7:9])
	r := []rune(s[1:])
	fmt.Println(b, r)
}
`)
	for _, want := range []string{
		"__s[__low..__high].to_string() }).as_bytes()",
		"__s[__low..].to_string() }).chars().map(|c| c as i32)",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("expected %q in:\n%s", want, rust)
		}
	}
}
