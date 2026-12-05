package main

import (
	"fmt"
	"sort"
	"sync"
)

type celsius float64

func main() {
	settings := map[string]any{
		"name":    "probe",
		"retries": 3,
		"ratio":   0.75,
		"temp":    celsius(21.5),
		"tags":    []string{"a", "b"},
		"unset":   nil,
	}
	var lines []string
	for k, v := range settings {
		lines = append(lines, fmt.Sprintf("%-8s %-10v %T", k, v, v))
	}
	sort.Strings(lines)
	for _, line := range lines {
		fmt.Println(line)
	}
	byType := map[string]int{}
	var mu sync.Mutex
	var wg sync.WaitGroup
	for _, v := range settings {
		name := fmt.Sprintf("%T", v)
		wg.Add(1)
		go func() {
			defer wg.Done()
			mu.Lock()
			defer mu.Unlock()
			byType[name]++
		}()
	}
	wg.Wait()
	fmt.Println(byType)
}
