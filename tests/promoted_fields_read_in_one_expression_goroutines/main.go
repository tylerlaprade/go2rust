// A field an embedded struct promotes, it.Tags, is read in the same
// expression as another field of the same struct, it.ID + len(it.Tags), and
// printed while nil. The goroutine makes the program use thread-safe cells,
// where a read holding a lock would wait on itself.
package main

import (
	"fmt"
	"strings"
)

type Meta struct {
	Version int
	Notes   []string
}

type Base struct {
	Meta
	ID   int
	Tags []string
}

type Item struct {
	Base
	Name  string
	Sizes []int
}

func (it *Item) Summary() string {
	return fmt.Sprintf("%s#%d v%d tags=%d notes=%d", it.Name, it.ID, it.Version, len(it.Tags), len(it.Notes))
}

func (it Item) Weight() int {
	return it.ID*10 + len(it.Tags) + it.Version
}

func (it *Item) Bump() {
	it.Version++
	it.Notes = append(it.Notes, fmt.Sprintf("bumped to %d with %d tags", it.Version, len(it.Tags)))
}

func pair(a, b int) string { return fmt.Sprint(a, "/", b) }

func both(id int, tags []string) string { return fmt.Sprint(id, strings.Join(tags, "+")) }

func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done
	it := &Item{Base: Base{ID: 1, Tags: []string{"a", "b"}}, Name: "widget"}
	x := it.ID + len(it.Tags)
	fmt.Println(x, pair(it.ID, len(it.Tags)), both(it.ID, it.Tags))
	fmt.Printf("%d %v %d %v\n", it.ID, it.Tags, it.Version, it.Notes)
	p := &it.ID
	*p += 4
	it.Tags = append(it.Tags, fmt.Sprint(it.ID))
	it.Bump()
	it.Bump()
	fmt.Println(it.Summary(), it.Weight())
	fmt.Println(it.Notes[len(it.Notes)-1], len(it.Notes)+it.Version)

	var v Item
	v.ID = 7
	v.Tags = []string{"z"}
	v.Version = v.ID + len(v.Tags)
	fmt.Println(v.Weight(), v.ID*len(v.Tags)+v.Version, v.Notes == nil)

	items := []Item{*it, v}
	total := 0
	for i := range items {
		items[i].Version += len(items[i].Tags)
		total += items[i].ID + items[i].Version
	}
	fmt.Println(total, items[0].Version, items[1].Version, it.Version)

	byName := map[string]*Item{"w": it}
	byName["w"].ID = byName["w"].ID + len(byName["w"].Tags)
	fmt.Println(it.ID, it.Base.ID, it.Base.Meta.Version == it.Version)
}
