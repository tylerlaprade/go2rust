// Package report prints stock for people to read.
package report

import (
	"fmt"
	"io"
	"sort"
	"strings"

	"example.com/inventory/store"
)

type Source interface {
	Lines() []store.Line
}

type Order func(a, b store.Line) bool

func ByValue(a, b store.Line) bool { return a.Value() > b.Value() }

func Write(w io.Writer, source Source, order Order) {
	lines := source.Lines()
	sort.SliceStable(lines, func(i, j int) bool { return order(lines[i], lines[j]) })

	total := 0
	totals := map[store.Kind]int{}
	for _, line := range lines {
		fmt.Fprintf(w, "%-6s %-9v %4d %8s\n", line.SKU, line.Kind, line.Quantity, money(line.Value()))
		total += line.Value()
		totals[line.Kind] += line.Value()
	}
	fmt.Fprintln(w, strings.Repeat("-", 30))
	fmt.Fprintln(w, "total", money(total), totals)
}

func money(cents int) string {
	return fmt.Sprintf("%d.%02d", cents/100, cents%100)
}
