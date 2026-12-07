package main

import (
	"fmt"
	"sort"
	"strings"
	"sync"
)

func label(s string, n int) string {
	s += strings.Repeat("!", n)
	return s
}

func main() {
	stock := map[string]int{"apple": 3, "pear": 0}
	var mu sync.Mutex
	var wg sync.WaitGroup
	var lines []string
	for name, n := range stock {
		name += ":"
		if n == 0 {
			name += " out"
		}
		wg.Add(1)
		go func() {
			defer wg.Done()
			mu.Lock()
			lines = append(lines, name)
			mu.Unlock()
		}()
	}
	wg.Wait()
	sort.Strings(lines)
	fmt.Println(lines)

	words := []string{"go", "rust"}
	results := make([]string, len(words))
	for i, w := range words {
		w += fmt.Sprint(i)
		w += w
		wg.Add(1)
		go func() {
			defer wg.Done()
			results[i] = w
		}()
	}
	wg.Wait()
	fmt.Println(results, words)

	for _, w := range [2]string{"x", "y"} {
		w += "z"
		fmt.Print(w)
	}
	fmt.Println()
	done := make(chan string)
	go func() { done <- label("hey", 2) }()
	fmt.Println(<-done)
}
