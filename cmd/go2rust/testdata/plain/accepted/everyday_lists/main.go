package main

import "fmt"

func sum(numbers [3]int) int {
	total := 0
	for _, n := range numbers {
		total += n
	}
	return total
}

func largest(numbers [3]int) int {
	most := numbers[0]
	for i := 1; i < len(numbers); i++ {
		if numbers[i] > most {
			most = numbers[i]
		}
	}
	return most
}

func main() {
	var numbers [5]int
	for i := 0; i < 5; i++ {
		numbers[i] = i * i
	}
	for i := range numbers {
		fmt.Println(i, numbers[i])
	}
	copied := numbers
	for i := 0; i < len(numbers); i++ {
		copied[i] = numbers[i]
	}
	fmt.Println(copied[4], copied == numbers)
	for i := len(numbers) - 1; i >= 0; i-- {
		fmt.Println(numbers[i])
	}
	list := []int{3, 9, 2}
	fmt.Println(list[0], len(list))
	words := []string{"a", "b"}
	words = append(words, "c")
	count := 0
	for i, w := range words {
		count++
		fmt.Println(i, w, count)
	}
	for i := range words {
		fmt.Println(i, words[i])
	}
	for range words {
		fmt.Println("word")
	}
	var filled []int
	for i := 0; i < 3; i++ {
		filled = append(filled, 7)
	}
	filled[0]++
	filled[1], filled[2] = filled[2], filled[1]
	for _, only := range []string{"one"} {
		fmt.Println(only)
	}
	grid := [2][2]int{{1, 2}, {3, 4}}
	for y := 0; y < 2; y++ {
		for x := 0; x < 2; x++ {
			fmt.Println(grid[y][x])
		}
	}
	for _, row := range grid {
		for _, cell := range row {
			fmt.Println(cell)
		}
	}
	ages := map[string]int{"ann": 3}
	ages["bob"] = 4
	ages["ann"]++
	if age, ok := ages["ann"]; ok {
		fmt.Println(age)
	}
	if _, ok := ages["cat"]; !ok {
		fmt.Println("no cat")
	}
	_, there := ages["bob"]
	delete(ages, "bob")
	fmt.Println(there, len(ages), ages["none"], filled[0])
	text := "héllo"
	for i, r := range text {
		fmt.Println(i, r)
	}
	fmt.Println(sum([3]int{1, 2, 3}), largest([3]int{4, 8, 1}))
}
