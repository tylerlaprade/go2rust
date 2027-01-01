package rows

import "fmt"

func Make(n int) [][]int {
	table := [][]int{}
	for i := 0; i < n; i++ {
		table = append(table, []int{i})
	}
	return table
}

func Next(table [][]int) [][]int {
	longer := [][]int{}
	for i := 0; i < len(table); i++ {
		longer = append(longer, []int{table[i][0] * 2})
	}
	longer = append(longer, []int{7})
	return longer
}

func Show(table [][]int) {
	for _, row := range table {
		fmt.Printf("%d ", row[0])
	}
	fmt.Println(len(table))
}

func Counts(table [][]int) []int {
	counts := []int{}
	for _, row := range table {
		counts = append(counts, row[0])
	}
	return counts
}

func Double(counts []int) []int {
	twice := make([]int, len(counts))
	for i := range counts {
		twice[i] = counts[i] * 2
	}
	return twice
}
