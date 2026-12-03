package main

import "fmt"

// A nil []any put in an interface is still nil when it comes back out.
func describe(a any) {
	v, ok := a.([]any)
	fmt.Println(ok, v == nil, len(v))
}

func kind(a any) string {
	switch v := a.(type) {
	case []any:
		return fmt.Sprint("[]any ", v == nil, len(v))
	case []int:
		return fmt.Sprint("[]int ", v == nil, len(v))
	default:
		return "other"
	}
}

type holder struct{ items []any }

// The same program with a goroutine, so every value is behind a lock.
func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done

	var s []any
	describe(s)
	describe([]any{})
	describe([]any{1, "x"})
	var h holder
	describe(h.items)
	describe(nil)
	var empty []any = nil
	describe(empty)

	var ints []int
	fmt.Println(kind(s), kind([]any{2}), kind(ints), kind([]int{3}), kind(nil))
	var a any = s
	fmt.Println(a == nil)
}
