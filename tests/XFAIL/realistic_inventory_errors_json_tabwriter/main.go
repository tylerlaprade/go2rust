package main

import (
	"encoding/json"
	"errors"
	"fmt"
	"os"
	"sort"
	"strings"
	"text/tabwriter"
)

type Category int

const (
	Hardware Category = iota
	Software
	Service
)

func (c Category) String() string {
	switch c {
	case Hardware:
		return "hardware"
	case Software:
		return "software"
	case Service:
		return "service"
	}
	return fmt.Sprintf("Category(%d)", int(c))
}

func (c Category) MarshalText() ([]byte, error) { return []byte(c.String()), nil }

type Item struct {
	SKU      string            `json:"sku"`
	Name     string            `json:"name"`
	Category Category          `json:"category"`
	Price    float64           `json:"price"`
	Qty      int               `json:"qty,omitempty"`
	Tags     []string          `json:"tags,omitempty"`
	Attrs    map[string]string `json:"attrs,omitempty"`
	internal int
}

type Inventory struct {
	items map[string]*Item
	log   []string
}

var ErrNotFound = errors.New("item not found")

type StockError struct {
	SKU       string
	Have, Ask int
}

func (e *StockError) Error() string {
	return fmt.Sprintf("insufficient stock for %s: have %d, asked %d", e.SKU, e.Have, e.Ask)
}

func NewInventory() *Inventory { return &Inventory{items: map[string]*Item{}} }

func (inv *Inventory) Add(it Item) {
	if old, ok := inv.items[it.SKU]; ok {
		old.Qty += it.Qty
		inv.log = append(inv.log, fmt.Sprintf("restock %s +%d", it.SKU, it.Qty))
		return
	}
	cp := it
	inv.items[it.SKU] = &cp
	inv.log = append(inv.log, "add "+it.SKU)
}

func (inv *Inventory) Take(sku string, n int) error {
	it, ok := inv.items[sku]
	if !ok {
		return fmt.Errorf("take %q: %w", sku, ErrNotFound)
	}
	if it.Qty < n {
		return fmt.Errorf("take: %w", &StockError{sku, it.Qty, n})
	}
	it.Qty -= n
	inv.log = append(inv.log, fmt.Sprintf("take %s -%d", sku, n))
	return nil
}

func (inv *Inventory) Sorted(less func(a, b *Item) bool) []*Item {
	out := make([]*Item, 0, len(inv.items))
	for _, it := range inv.items {
		out = append(out, it)
	}
	sort.Slice(out, func(i, j int) bool { return less(out[i], out[j]) })
	return out
}

func (inv *Inventory) Value() (total float64, byCat map[Category]float64) {
	byCat = make(map[Category]float64)
	for _, it := range inv.items {
		v := it.Price * float64(it.Qty)
		total += v
		byCat[it.Category] += v
	}
	return
}

func main() {
	inv := NewInventory()
	inv.Add(Item{SKU: "HW-100", Name: "Keyboard", Category: Hardware, Price: 49.99, Qty: 12, Tags: []string{"usb", "input"}})
	inv.Add(Item{SKU: "SW-200", Name: "Editor License", Category: Software, Price: 120, Qty: 3, Attrs: map[string]string{"seats": "5", "term": "1y"}})
	inv.Add(Item{SKU: "SV-300", Name: "Support Plan", Category: Service, Price: 999.5, Qty: 1})
	inv.Add(Item{SKU: "HW-101", Name: "Mouse", Category: Hardware, Price: 19.5, Qty: 30, internal: 7})
	inv.Add(Item{SKU: "HW-100", Qty: 8})

	for _, req := range []struct {
		sku string
		n   int
	}{{"HW-100", 5}, {"HW-999", 1}, {"SV-300", 2}, {"HW-101", 30}} {
		err := inv.Take(req.sku, req.n)
		var se *StockError
		switch {
		case err == nil:
			fmt.Println("ok:", req.sku, req.n)
		case errors.Is(err, ErrNotFound):
			fmt.Println("missing:", err)
		case errors.As(err, &se):
			fmt.Printf("short by %d: %v\n", se.Ask-se.Have, err)
		default:
			fmt.Println("other:", err)
		}
	}

	w := tabwriter.NewWriter(os.Stdout, 0, 8, 2, ' ', tabwriter.AlignRight|tabwriter.Debug)
	fmt.Fprintln(w, "SKU\tName\tCategory\tPrice\tQty\t")
	for _, it := range inv.Sorted(func(a, b *Item) bool {
		if a.Category != b.Category {
			return a.Category < b.Category
		}
		return a.Price > b.Price
	}) {
		fmt.Fprintf(w, "%s\t%s\t%v\t%.2f\t%d\t\n", it.SKU, it.Name, it.Category, it.Price, it.Qty)
	}
	w.Flush()

	total, byCat := inv.Value()
	fmt.Printf("total value: %10.2f\n", total)
	cats := make([]Category, 0, len(byCat))
	for c := range byCat {
		cats = append(cats, c)
	}
	sort.Slice(cats, func(i, j int) bool { return cats[i] < cats[j] })
	for _, c := range cats {
		fmt.Printf("  %-9s %8.2f %5.1f%%\n", c, byCat[c], 100*byCat[c]/total)
	}
	fmt.Println(byCat)

	b, err := json.MarshalIndent(inv.Sorted(func(a, b *Item) bool { return a.SKU < b.SKU }), "", "  ")
	if err != nil {
		panic(err)
	}
	fmt.Println(string(b))

	var back []Item
	if err := json.Unmarshal(b, &back); err != nil {
		fmt.Println("unmarshal error:", err)
	}
	fmt.Printf("%d items back, first %+v\n", len(back), back[0])
	fmt.Println(strings.Join(inv.log, "; "))
	var bad struct{ Price float64 }
	err = json.Unmarshal([]byte(`{"Price": "cheap"}`), &bad)
	fmt.Println(err)
}
