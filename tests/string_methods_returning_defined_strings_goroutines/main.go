// A String method that returns a defined string type is not fmt.Stringer's:
// values printed from goroutines print as their fields.
package main

import (
	"fmt"
	"sync"
)

type Label string

type Tag struct{ S string }

func (t Tag) String() Label { return Label("tag" + t.S) }

type Real struct{ N int }

func (r Real) String() string { return fmt.Sprintf("real-%d", r.N) }

func main() {
	out := make([]string, 3)
	var wg sync.WaitGroup
	wg.Add(3)
	go func() { defer wg.Done(); out[0] = fmt.Sprint(Tag{"a"}) }()
	go func() { defer wg.Done(); out[1] = fmt.Sprintf("%v|%s", &Tag{"b"}, Tag{"b"}.String()) }()
	go func() { defer wg.Done(); out[2] = fmt.Sprint([]any{Tag{"c"}, Real{3}}) }()
	wg.Wait()
	for _, s := range out {
		fmt.Println(s)
	}
}
