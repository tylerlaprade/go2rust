package inv

import (
	"fmt"

	"example.com/embedtwoassertedgo/shapes"
)

// Pricer is asserted from an imported interface that embeds two others.
type Pricer interface {
	Price() int
}

func Total(items []shapes.Item) int {
	total := 0
	for _, it := range items {
		if p, ok := it.(Pricer); ok {
			total += p.Price()
			fmt.Printf("%s (size %d) costs %d\n", it.Name(), it.Size(), p.Price())
		} else {
			fmt.Printf("%s (size %d) has no price\n", it.Name(), it.Size())
		}
	}
	return total
}

func Kind(it shapes.Item) string {
	switch v := it.(type) {
	case shapes.Box:
		return "box " + v.Label
	case shapes.Bag:
		return "bag " + v.Label
	}
	return "unknown"
}
