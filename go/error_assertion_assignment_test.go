package main

import (
	"strings"
	"testing"
)

// err = r.(error) assigns the error the assertion gives, which is no
// variable's cell.
func TestErrorAssertionAssignment(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func main() {
	var err error
	var r any = fmt.Errorf("x")
	err = r.(error)
	fmt.Println(err)
}
`)
	if strings.Contains(rust, "let __rhs_holder = ({") || !strings.Contains(rust, "{ let new_val = ({") {
		t.Fatalf("err = r.(error) should assign the asserted error as a value:\n%s", rust)
	}
}
