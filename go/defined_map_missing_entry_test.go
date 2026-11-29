package main

import (
	"strings"
	"testing"
)

// TestMissingDefinedMapEntryIsANilMap checks that m[k], for a map whose
// values are of a defined map type, reads a missing entry as a nil map of
// that type, so m[k]["x"] = 1 reports the nil map instead of unwrapping
// nothing (#434).
func TestMissingDefinedMapEntryIsANilMap(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

type Inner map[string]int

func main() {
	m := map[string]Inner{}
	m["a"]["x"] = 1
}
`)
	if !strings.Contains(rust, ".as_ref().map(|__named| __named.0.clone()).unwrap_or_else(|| Rc::new(RefCell::new(None)))") {
		t.Fatalf("a missing entry should be a nil Inner:\n%s", rust)
	}
}
