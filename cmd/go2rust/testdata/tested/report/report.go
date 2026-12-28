package report

import (
	"fmt"

	"example.com/app/store"
)

var _ = func() int { fmt.Println("start: report var"); return 1 }()

func Show(i *store.Item) string { return fmt.Sprintf("item %d", i.Value()) }

func Pair(i *store.Item) bool {
	first := struct{ Left, Right *store.Item }{i, i}
	second := struct{ Left, Right *store.Item }{i, store.New(1)}
	return first == second
}
