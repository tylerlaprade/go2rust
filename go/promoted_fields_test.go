package main

import (
	"strings"
	"testing"
)

// A promoted field is read as its path, it.Base.Tags, through shared
// borrows, so it can be read in one expression with another field of it.
func TestPromotedFieldIsReadThroughItsPath(t *testing.T) {
	rust, err := TranspileSource(`package main

import "fmt"

type Base struct {
	ID   int
	Tags []string
}

type Item struct {
	Base
}

type Holder struct {
	*Base
}

func main() {
	it := &Item{Base: Base{ID: 1}}
	x := it.ID + len(it.Tags)
	h := Holder{&Base{ID: 2}}
	fmt.Println(x, h.ID)
}
`)
	if err != nil {
		t.Fatal(err)
	}
	var line string
	for _, l := range strings.Split(rust, "\n") {
		if strings.Contains(l, "let mut x = ") {
			line = l
		}
	}
	if line == "" {
		t.Fatalf("no x:\n%s", rust)
	}
	if strings.Contains(line, "borrow_mut") {
		t.Fatalf("it.ID + len(it.Tags) takes a mutable borrow:\n%s", line)
	}
	if !strings.Contains(line, ".base.borrow().as_ref().unwrap()).tags.clone()") {
		t.Fatalf("it.Tags is not read through it.Base:\n%s", line)
	}
}
