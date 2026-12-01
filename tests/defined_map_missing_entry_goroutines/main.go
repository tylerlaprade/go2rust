// A missing entry of a map of a defined map type is a nil map of that type:
// a write into it panics as a nil map does, and reads find nothing (#434).
package main

import "fmt"

type Inner map[string]int

func okey() string { return "x" }

func write(defined map[string]Inner, k string) {
	defer func() { fmt.Println("recovered:", recover()) }()
	defined[k]["k"] = 1
}

func main() {
	defined := map[string]Inner{"y": {}}
	write(defined, okey())
	write(defined, "y")
	fmt.Println(defined, len(defined["x"]), defined["x"] == nil, defined["x"]["k"])
	for k, v := range defined["missing"] {
		fmt.Println(k, v)
	}
	done := make(chan bool)
	go func() {
		write(defined, "z")
		done <- true
	}()
	<-done
}
