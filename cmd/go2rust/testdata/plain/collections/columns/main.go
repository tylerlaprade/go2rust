package main

import "fmt"

func columns(n int) [][]string {
	columns := [][]string{}
	for i := 0; i < n; i++ {
		columns = append(columns, []string{})
	}
	for _, value := range []string{"one", "two"} {
		for col := 0; col < n; col++ {
			columns[col] = append(columns[col], value)
		}
	}
	return columns
}

func main() { a := columns(2); fmt.Println(a[0][0], a[1][1]) }
