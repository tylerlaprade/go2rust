package main

import (
	"strings"
	"testing"
)

// TestDefinedBoolMapKeyHasAnOrder checks that a defined bool type gets the
// PartialOrd, Eq and Ord a BTreeMap key needs (#449), and that a constant
// key such as true is written as its value.
func TestDefinedBoolMapKeyHasAnOrder(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Flag bool

func main() {
	m := map[Flag][]string{}
	m[true] = append(m[true], "a")
	fmt.Println(m)
}
`)
	for _, want := range []string{"impl PartialOrd for Flag {", "impl Eq for Flag {}", "impl Ord for Flag {"} {
		if !strings.Contains(rust, want) {
			t.Fatalf("Flag should have %q:\n%s", want, rust)
		}
	}
	if strings.Contains(rust, "true_") {
		t.Fatalf("the key true should not be written as a variable:\n%s", rust)
	}
}
