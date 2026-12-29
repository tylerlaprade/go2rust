package main

import "fmt"

func main() {
	m := map[string]string{"a": "b", "b": "c"}
	delete(m, m["a"])
	fmt.Println(m["a"], len(m))
}
