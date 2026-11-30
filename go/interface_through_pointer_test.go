package main

import (
	"strings"
	"testing"
)

func TestInterfaceReadThroughPointerCopiesTheHandle(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func main() {
	var y any = 1
	q := &y
	z := *q
	*q = "t"
	fmt.Println(z, y)
}
`)
	if !strings.Contains(rust, "let mut z = go_any_handle_copy(&q);") {
		t.Fatalf("*q should read a copy of the value the handle holds:\n%s", rust)
	}
}
