// A pointer method that changes its struct only by calling a method
// promoted from an embedded field, l.Put(e) with Put declared on the
// embedded Bag, in a program that imports packages translated from source:
// the outer method changes the struct, as Put does.
package main

import (
	"fmt"
	"sort"
	"strings"
)

type Bag struct {
	items []string
}

func (b *Bag) Put(v string) { b.items = append(b.items, v) }
func (b *Bag) Len() int     { return len(b.items) }

type Tags struct {
	Bag
	seen map[string]bool
}

func (t *Tags) Add(tag string) {
	tag = strings.ToLower(tag)
	if t.seen[tag] {
		return
	}
	t.seen[tag] = true
	t.Put(tag)
}

func (t *Tags) AddAll(tags ...string) {
	for _, tag := range tags {
		t.Add(tag)
	}
}

type Doc struct {
	*Tags
	title string
}

func (d *Doc) Tag(tag string) { d.Add(tag) }

func main() {
	t := &Tags{seen: map[string]bool{}}
	t.AddAll("Go", "rust", "GO", "wasm")
	sorted := append([]string(nil), t.items...)
	sort.Strings(sorted)
	fmt.Println(t.Len(), sorted)
	d := &Doc{Tags: &Tags{seen: map[string]bool{}}, title: "notes"}
	d.Tag("Draft")
	d.Tag("draft")
	d.Tag("Final")
	fmt.Println(d.title, d.Len(), d.items)
}
