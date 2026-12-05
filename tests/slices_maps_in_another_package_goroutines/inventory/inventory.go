// Package inventory calls slices, maps and cmp: its copies of them are
// written once per instantiation, as the main package's are.
package inventory

import (
	"cmp"
	"maps"
	"slices"
	"strings"
)

type Item struct {
	Name  string
	Qty   int
	Price float64
}

type Stock map[string]Item

func (s Stock) Names() []string { return slices.Sorted(maps.Keys(s)) }

func (s Stock) Report() string {
	var b strings.Builder
	for _, name := range s.Names() {
		it := s[name]
		b.WriteString(name)
		b.WriteByte('=')
		b.WriteString(strings.Repeat("#", it.Qty))
		b.WriteByte(' ')
	}
	return strings.TrimSpace(b.String())
}

func (s Stock) ByValue() []Item {
	items := slices.Collect(maps.Values(s))
	slices.SortFunc(items, func(a, b Item) int {
		if c := cmp.Compare(float64(b.Qty)*b.Price, float64(a.Qty)*a.Price); c != 0 {
			return c
		}
		return strings.Compare(a.Name, b.Name)
	})
	return items
}

func (s Stock) Restock(min int) Stock {
	out := maps.Clone(s)
	for name, it := range out {
		if it.Qty < min {
			it.Qty = min
			out[name] = it
		}
	}
	return out
}

func Largest(qtys []int) (int, int) {
	if len(qtys) == 0 {
		return -1, 0
	}
	m := slices.Max(qtys)
	return slices.Index(qtys, m), m
}

func Has(names []string, name string) bool {
	return slices.Contains(names, name) && !slices.ContainsFunc(names, func(n string) bool { return n == "" })
}
