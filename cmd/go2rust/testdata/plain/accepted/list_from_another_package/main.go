package main

import (
	"example.org/p_list_from_another_package/rows"
	"fmt"
	"math/rand"
	"time"
)

func main() {
	rand.New(rand.NewSource(time.Now().Unix()))
	table := rows.Make(3)
	for i := 0; i < 3; i++ {
		rows.Show(table)
		table = rows.Next(table)
	}
	counts := rows.Counts(table)
	counts = rows.Double(counts)
	fmt.Println(len(table), counts[0], counts[2])
}
