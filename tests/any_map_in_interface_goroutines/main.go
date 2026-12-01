package main

import "fmt"

// A map of interface values held in an interface prints as fmt prints the
// map, each value inside it (#431).

func describe(v any) string {
	return fmt.Sprintf("%v", v)
}

func main() {
	doc := map[string]any{
		"inner": map[string]any{"b": 1, "c": "two"},
		"list":  []any{1, "x"},
		"n":     3.5,
	}
	fmt.Println(doc)
	var v any = map[string]any{"k": map[string]int{"z": 2}}
	fmt.Println(v, describe(v))
	byID := map[int]any{2: "two", 1: map[string]any{"deep": true}}
	var w any = byID
	fmt.Printf("%v|%v\n", w, byID)
	doc["inner"].(map[string]any)["b"] = 9
	fmt.Println(doc["inner"])
	var empty any = map[string]any{}
	fmt.Println(empty)

	done := make(chan string)
	go func() {
		done <- describe(doc)
	}()
	fmt.Println(<-done)
}
