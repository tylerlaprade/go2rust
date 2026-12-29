package main

import "fmt"

func step(what string, n int) int {
	fmt.Println(what, n)
	return n
}

func main() {
	order := []int{2, 0, 1}
	marks := []int{10, 20, 30}
	marks[order[0]], order[0] = 5, 1
	fmt.Println(marks[0], marks[1], marks[2], order[0])

	order[0], marks[order[0]], order[1] = 2, 6, order[0]
	fmt.Println(marks[0], marks[1], marks[2], order[0], order[1])

	marks[order[step("first", 1)]], order[step("second", 2)] = step("third", 7), marks[step("fourth", 0)]
	fmt.Println(marks[0], marks[1], marks[2], order[0], order[1], order[2])

	at := map[string]int{"a": 1, "b": 2}
	names := []string{"a", "b"}
	names[0], at[names[0]], at[names[1]] = "c", at[names[1]], at[names[0]]
	fmt.Println(names[0], names[1], at["a"], at["b"], at["c"])

	at[names[0]], names[at["b"]] = 8, "d"
	fmt.Println(names[0], names[1], at["a"], at["b"], at["c"])

	marks[at["b"]], at["b"], marks[0] = at["a"], 0, marks[at["b"]]
	fmt.Println(marks[0], marks[1], marks[2], at["b"])
}
