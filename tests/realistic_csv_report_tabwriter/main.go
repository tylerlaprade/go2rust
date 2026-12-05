package main

import (
	"bufio"
	"encoding/csv"
	"fmt"
	"io"
	"os"
	"sort"
	"strconv"
	"strings"
	"text/tabwriter"
)

const data = `region,product,units,price
north,widget,10,2.50
south,widget,4,2.50
north,gadget,"3",10.00
east,"gizmo, deluxe",1,99.99
south,gadget,7,10.00
west,widget,x,2.50
north,widget,5,2.75
`

type sale struct {
	region, product string
	units           int
	price           float64
}

func load(r io.Reader) ([]sale, []error) {
	cr := csv.NewReader(r)
	header, err := cr.Read()
	if err != nil {
		return nil, []error{err}
	}
	col := map[string]int{}
	for i, h := range header {
		col[h] = i
	}
	var out []sale
	var errs []error
	line := 1
	for {
		rec, err := cr.Read()
		if err == io.EOF {
			break
		}
		line++
		if err != nil {
			errs = append(errs, err)
			continue
		}
		units, err := strconv.Atoi(rec[col["units"]])
		if err != nil {
			errs = append(errs, fmt.Errorf("line %d: %w", line, err))
			continue
		}
		price, _ := strconv.ParseFloat(rec[col["price"]], 64)
		out = append(out, sale{rec[col["region"]], rec[col["product"]], units, price})
	}
	return out, errs
}

func main() {
	sales, errs := load(strings.NewReader(data))
	for _, e := range errs {
		fmt.Println("skip:", e)
	}
	type key struct{ region, product string }
	totals := map[key]float64{}
	units := map[string]int{}
	for _, s := range sales {
		totals[key{s.region, s.product}] += float64(s.units) * s.price
		units[s.product] += s.units
	}
	keys := make([]key, 0, len(totals))
	for k := range totals {
		keys = append(keys, k)
	}
	sort.Slice(keys, func(i, j int) bool {
		if keys[i].region != keys[j].region {
			return keys[i].region < keys[j].region
		}
		return keys[i].product < keys[j].product
	})
	w := tabwriter.NewWriter(os.Stdout, 0, 8, 2, ' ', tabwriter.AlignRight|tabwriter.Debug)
	fmt.Fprintln(w, "region\tproduct\trevenue\t")
	for _, k := range keys {
		fmt.Fprintf(w, "%s\t%s\t%.2f\t\n", k.region, k.product, totals[k])
	}
	w.Flush()

	bw := bufio.NewWriter(os.Stdout)
	cw := csv.NewWriter(bw)
	products := make([]string, 0, len(units))
	for p := range units {
		products = append(products, p)
	}
	sort.Strings(products)
	for _, p := range products {
		cw.Write([]string{p, strconv.Itoa(units[p]), strconv.Quote(strings.ToUpper(p))})
	}
	cw.Flush()
	fmt.Fprintf(bw, "buffered %d bytes before flush\n", bw.Buffered())
	bw.Flush()
}
