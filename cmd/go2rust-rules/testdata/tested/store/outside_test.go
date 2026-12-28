package store_test

import (
	"fmt"
	"os"
	"testing"

	"example.com/app/report"
	"example.com/app/store"
)

var outside = func() int { fmt.Println("start: outside var"); return 1 }()

func init() { fmt.Println("start: outside init") }

func TestReport(t *testing.T) {
	before := store.Made()
	item := store.New(7)
	if got := report.Show(item); got != "item 7" {
		t.Error(got)
	}
	if store.Made() != before+1 {
		t.Error("two stores")
	}
	t.Log(store.Secret(item), report.Pair(item))
	pair := struct {
		Item *store.Item
		n    int
	}{item, 2}
	t.Logf("%T", pair)
}

func TestData(t *testing.T) {
	for _, name := range []string{"testdata/word.txt", "../testdata/word.txt", "../shared/testdata/word.txt"} {
		text, err := os.ReadFile(name)
		t.Logf("%q %v", text, err)
	}
}

func ExampleNew() {
	fmt.Println(store.New(5).Value())
	// Output: 5
}
