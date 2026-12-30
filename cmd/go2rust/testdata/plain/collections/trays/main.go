package main

import "fmt"

func spelling(items []string) [][]string {
	trays := [][]string{}
	for i := 0; i < 2; i++ {
		trays = append(trays, []string{})
	}
	for j := 0; j < 3; j++ {
		for slot := 0; slot < 2; slot++ {
			trays[slot] = append(trays[slot], items[j+slot])
		}
	}
	return trays
}

func lengths(trays [][]string) []uint {
	totals := []uint{}
	for _, words := range trays {
		first := words[0]
		var count uint
		for _, word := range words[1:] {
			if word != first {
				count++
			}
		}
		totals = append(totals, count)
	}
	return totals
}

func main() {
	names := []string{"pea", "pea", "corn", "bean"}
	groups := spelling(names)
	for _, words := range groups {
		for j, word := range words {
			fmt.Printf("%s ", word)
			if j != len(words)-1 {
				fmt.Print(",")
			}
		}
		fmt.Println()
	}
	sizes := lengths(groups)
	for i, size := range sizes {
		fmt.Println(i+1, size)
	}
}
