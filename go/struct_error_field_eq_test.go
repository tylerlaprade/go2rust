package main

import (
	"strings"
	"testing"
)

// A struct with an error field compares the field as == compares two
// errors, and orders it when the struct keys a map; == on the field's
// Option<Arc<dyn Error>> did not build.
func TestStructErrorFieldComparesAsTheSameError(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import (
	"errors"
	"fmt"
)

type result struct {
	id  int
	err error
}

func main() {
	busy := errors.New("busy")
	seen := map[result]bool{{1, busy}: true}
	fmt.Println(result{1, busy} == result{1, busy}, seen[result{1, nil}])
}
`)
	eq := rust[strings.Index(rust, "impl PartialEq for result"):]
	eq = eq[:strings.Index(eq, "\n}\n")]
	errField := eq[strings.Index(eq, "self.err"):]
	if !strings.Contains(errField, "std::ptr::addr_eq(&**__l, &**__r)") || strings.Contains(errField, "__left == __right") {
		t.Fatalf("the error field should compare as the same error:\n%s", eq)
	}
	ord := rust[strings.Index(rust, "impl Ord for result"):]
	ord = ord[:strings.Index(ord, "\n}\n")]
	if !strings.Contains(ord, "(__l.to_string(), std::ptr::addr_of!(**__l) as *const () as usize)") {
		t.Fatalf("the error field should order by text, then by address:\n%s", ord)
	}
}
