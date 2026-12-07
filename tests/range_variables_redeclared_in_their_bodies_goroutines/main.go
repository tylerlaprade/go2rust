// Range variables redeclared in their loop's body, i, w := i, w and
// w := w for closures and goroutines, k, v := k, v over a map and
// i := i * 2 over an int: each new variable is a variable of the body, which
// a closure captures and a later statement reads.
package main

import (
	"fmt"
	"sort"
	"strings"
	"sync"
)

func main() {
	words := []string{"go", "rust", "zig"}
	var fns []func() string
	for i, w := range words {
		i, w := i, w
		fns = append(fns, func() string { return fmt.Sprint(i, w) })
	}
	for _, f := range fns {
		fmt.Print(f(), " ")
	}
	fmt.Println()
	var mu sync.Mutex
	var wg sync.WaitGroup
	res := map[string]int{}
	for _, w := range words {
		w := w
		wg.Add(1)
		go func() {
			defer wg.Done()
			mu.Lock()
			res[strings.ToUpper(w)] = len(w)
			mu.Unlock()
		}()
	}
	wg.Wait()
	keys := make([]string, 0)
	for k := range res {
		keys = append(keys, k)
	}
	sort.Strings(keys)
	fmt.Println(keys, res["RUST"])
	lens := map[string]int{}
	for k, v := range map[string][]int{"a": {1}, "b": {2, 3}} {
		k, v := k, v
		v = append(v, 9)
		lens[k] = len(v)
	}
	fmt.Println(lens["a"], lens["b"])
	total := 0
	for i := range 5 {
		i := i * 2
		total += i
	}
	fmt.Println(total)
}
