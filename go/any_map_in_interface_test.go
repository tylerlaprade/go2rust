package main

import (
	"strings"
	"testing"
)

// TestAnyMapInInterfacePrints checks that format_any has a case for a
// map[string]any boxed in an interface, printing it through
// format_any_map, which the program then writes (#431).
func TestAnyMapInInterfacePrints(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

func main() {
	var v any = map[string]any{"k": 1}
	fmt.Println(v)
}
`)
	if !strings.Contains(rust, "downcast_ref::<Rc<RefCell<Option<BTreeMap<String, Rc<RefCell<Option<Box<dyn Any>>>>>>>>>() {\n        format_any_map(v)") {
		t.Fatalf("format_any should print a boxed map[string]any through format_any_map:\n%s", rust)
	}
	if !strings.Contains(rust, "fn format_any_map<") {
		t.Fatalf("format_any_map should be written:\n%s", rust)
	}
}
