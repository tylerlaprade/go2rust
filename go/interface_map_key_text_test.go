package main

import (
	"strings"
	"testing"
)

// A map keyed by an interface ordered its keys by their Display, and a *T
// whose String reads the map printed through String: the map's write lock
// was taken again, and two pointers with one String were one place in the
// order. The keys order by __go_key_text, which is a pointer's address.
func TestInterfaceMapKeysOrderByKeyTextNotString(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Obj interface{ String() string }

type Node struct{ name string }

var registry = map[Obj]int{}

func (n *Node) String() string { return fmt.Sprint(n.name, len(registry)) }

func main() {
	a, b := &Node{"a"}, &Node{"a"}
	registry[a] = 1
	registry[b] = 2
	fmt.Println(len(registry))
}
`)
	if !strings.Contains(rust, "fn __go_key_text(&self) -> String { format!(\"{}\", self) }") {
		t.Fatalf("the trait should declare __go_key_text:\n%s", rust)
	}
	start := strings.Index(rust, "    fn __go_key_text(&self) -> String {\n")
	if start < 0 {
		t.Fatalf("the pointer wrapper should override __go_key_text:\n%s", rust)
	}
	override := rust[start:]
	override = override[:strings.Index(override, "\n    }\n")]
	if !strings.Contains(override, "format!(\"{:p}\", __v as *const _)") {
		t.Fatalf("a pointer's key text should be its address:\n%s", override)
	}
	start = strings.Index(rust, "fn identity(&self) -> (u64, String) {")
	if start < 0 {
		t.Fatalf("expected the key's identity:\n%s", rust)
	}
	identity := rust[start:]
	identity = identity[:strings.Index(identity, "\n    }\n")]
	if !strings.Contains(identity, "__go_key_text()") || strings.Contains(identity, "format!(\"{}\", __v)") {
		t.Fatalf("the identity should be the key text, not Display:\n%s", identity)
	}
}
