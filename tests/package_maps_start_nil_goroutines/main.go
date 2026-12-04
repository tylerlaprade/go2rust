package main

import (
	"fmt"
	"sort"
)

type Handler func(string) string

var registry map[string]Handler
var counts map[string]int
var seeded = map[string]int{"a": 1}

func register(name string, h Handler) {
	if registry == nil {
		registry = make(map[string]Handler)
	}
	registry[name] = h
}

func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done
	fmt.Println(registry == nil, len(registry), counts["x"], counts == nil, seeded == nil)
	v, ok := counts["x"]
	fmt.Println(v, ok, counts)
	for k := range counts {
		fmt.Println("never", k)
	}
	delete(counts, "x")
	register("up", func(s string) string { return s + "!" })
	register("down", func(s string) string { return "(" + s + ")" })
	names := make([]string, 0, len(registry))
	for n := range registry {
		names = append(names, n)
	}
	sort.Strings(names)
	for _, n := range names {
		fmt.Println(n, registry[n]("go"))
	}
	defer func() { fmt.Println("recovered:", recover()) }()
	counts["x"] = 1
}
