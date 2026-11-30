package main

import (
	"strings"
	"testing"
)

func TestAliasOfDefinedScalarIsItsNewtype(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Count int
type Alias = Count

func main() {
	c := Count(1)
	m := map[string]Alias{"a": c}
	s := []Alias{c, 2}
	fmt.Println(m["a"], s)
}
`)
	if !strings.Contains(rust, "BTreeMap::<String, Rc<RefCell<Option<Count>>>>") || strings.Contains(rust, "BTreeMap::<String, Rc<RefCell<Option<i64>>>>") {
		t.Fatalf("map[string]Alias should hold Count values:\n%s", rust)
	}
}
