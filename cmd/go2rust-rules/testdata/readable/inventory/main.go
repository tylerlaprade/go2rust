package main

import (
	"errors"
	"fmt"
	"os"

	"example.com/inventory/report"
	"example.com/inventory/store"
)

func main() {
	stock := store.New(store.LowAt(5))
	stock.Add(store.Item{SKU: "bolt", Price: 25, Kind: store.Hardware}, 100)
	stock.Add(store.Item{SKU: "saw", Price: 1999, Kind: store.Tool}, 4)
	stock.Add(store.Item{SKU: "glue", Price: 450, Kind: store.Supply}, 12)

	if err := stock.Remove("glue", 9); err != nil {
		fmt.Println(err)
	}
	err := stock.Remove("saw", 7)
	var shortage *store.ShortageError
	if errors.As(err, &shortage) {
		fmt.Println(err, "missing", shortage.Missing())
	}
	if err := stock.Remove("nail", 1); errors.Is(err, store.ErrNotFound) {
		fmt.Println(err)
	}

	report.Write(os.Stdout, stock, report.ByValue)
	fmt.Println("low:", stock.Low())
}
