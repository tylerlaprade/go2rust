package main

import "fmt"

var events = make(chan string, 2)
var quit = make(chan struct{})

func kind(v any) string {
	switch x := v.(type) {
	case chan string:
		return fmt.Sprint("chan string with cap ", cap(x))
	case chan int:
		return "chan int"
	case chan struct{}:
		return "signal"
	}
	return "other"
}

type registry struct {
	subscribers []any
}

func (r *registry) has(v any) bool {
	for _, s := range r.subscribers {
		if s == v {
			return true
		}
	}
	return false
}

func main() {
	local := make(chan int)
	other := make(chan int)
	fmt.Println(kind(events), kind(local), kind(quit), kind(1))

	var box any = events
	if ch, ok := box.(chan string); ok {
		ch <- "hello"
		fmt.Println(<-events)
	}
	fmt.Println(box == any(events), any(local) == any(local), any(local) == any(other))

	r := &registry{subscribers: []any{events, local}}
	fmt.Println(r.has(events), r.has(local), r.has(other), r.has(quit))
}
