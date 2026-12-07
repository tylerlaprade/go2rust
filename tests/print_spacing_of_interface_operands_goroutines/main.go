package main

import (
	"fmt"
	"os"
	"strings"
	"sync"
)

func pick(i int) any {
	if i == 0 {
		return "s"
	}
	return i
}

func main() {
	var v any = []any{"a", 2}
	xs := []any{"b", 3}
	m := map[string]any{"k": "c", "n": 7}
	out := make([]string, 3)
	var wg sync.WaitGroup
	wg.Add(1)
	go func() {
		defer wg.Done()
		out[0] = fmt.Sprint(v.([]any)[0], 4, xs[0], 5, m["k"], 6, m["n"], 6)
		out[1] = fmt.Sprint(pick(0), pick(1), pick(2), xs[1], xs[1], m["missing"], 1)
		var b strings.Builder
		fmt.Fprint(&b, xs[0], 1, xs[1], 2)
		out[2] = b.String()
	}()
	wg.Wait()
	fmt.Println(strings.Join(out, "|"))
	fmt.Print(m["k"], 8, "\n")
	fmt.Fprint(os.Stdout, pick(3), pick(0), "\n")
}
