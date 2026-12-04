package main

import (
	"strings"
	"testing"
)

// c++ of a defined float type steps the newtype by a float, as c++ of a
// defined integer type steps it by an integer.
func TestDefinedFloatIncrement(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Celsius float64

func main() {
	var c Celsius = 1.5
	c++
	temps := []Celsius{1}
	temps[0]--
	fmt.Println(c, temps)
}
`)
	for _, want := range []string{
		"*guard = Some(guard.as_ref().unwrap().clone() + 1 as f64);",
		"- 1.0;",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("expected %q in:\n%s", want, rust)
		}
	}
}
