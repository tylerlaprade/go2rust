package main

import "fmt"

func main() {
	m := map[string]string{"x": "hi"}
	for k, v := range m {
		s := []string{v}
		s = append(s, k)
		fmt.Println(s[0], s[1])
	}
	fmt.Println(m["x"])
}
