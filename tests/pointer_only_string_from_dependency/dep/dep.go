package dep

import "fmt"

// Item's String has a pointer receiver: an Item prints its fields, and an
// *Item prints through String.
type Item struct{ N int }

func (i *Item) String() string { return fmt.Sprint("item", i.N) }

type Holder struct {
	Ptr    *Item
	Values []Item
}

func NewHolder(n int) Holder {
	return Holder{Ptr: &Item{n}, Values: []Item{{n + 1}}}
}
