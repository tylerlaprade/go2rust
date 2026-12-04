package main

import (
	"strings"
	"testing"
)

// A type switch whose every case returns ends with unreachable!() as a
// statement, so panic("not reached") after it still parses.
func TestUnreachableCodeAfterTerminatingTypeSwitch(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func kind(x any) string {
	switch x.(type) {
	case int:
		return "int"
	default:
		return "other"
	}
	panic("not reached")
}

func main() { fmt.Println(kind(3)) }
`)
	if !strings.Contains(rust, "unreachable!();") {
		t.Fatalf("the terminating type switch should end with a statement:\n%s", rust)
	}
}
