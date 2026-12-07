package main

import "fmt"

func total(xs []any) (n int) {
	for _, x := range xs {
		if i, ok := x.(int); ok {
			n += i
		}
	}
	return
}

func main() {
	var v any = []any{"a", 2, 3.5, []any{10, 20}}
	doc := map[string]any{"items": []any{map[string]any{"id": 1}, map[string]any{"id": 2}}}
	fmt.Println(v.([]any)[0], len(v.([]any)), v.([]any)[3].([]any)[1])
	fmt.Println(v.([]any)[1:3], total(v.([]any)), total(v.([]any)[3].([]any)))
	for i, x := range v.([]any) {
		fmt.Print(i, ":", x, " ")
	}
	fmt.Println()
	more := append(v.([]any), "tail")
	fmt.Println(len(more), more[4], len(v.([]any)))
	first := doc["items"].([]any)[0].(map[string]any)["id"]
	fmt.Println(first, len(doc["items"].([]any)), doc["items"].([]any)[1])
	if xs, ok := v.([]any); ok {
		xs[0] = "changed"
	}
	fmt.Println(v.([]any)[0], v)
}
