package main

import (
	"strings"
	"testing"
)

// A variable read into an element of a []any literal is copied in a let of
// its own, so its borrow or lock ends before &it, printed through String,
// takes it again (#564).
func TestInterfaceLiteralElementReleasesTheVariable(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Item struct{ N int }

func (i Item) String() string { return fmt.Sprint("item", i.N) }

func main() {
	it := Item{5}
	fmt.Println([]any{it, &it})
}
`)
	if !strings.Contains(rust, "{ let __element = (*it.") || !strings.Contains(rust, ".__go_value_clone(); __element }") {
		t.Fatalf("the element should copy it in a let of its own:\n%s", rust)
	}
}
