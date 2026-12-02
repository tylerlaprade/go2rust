package main

import "fmt"

// Blank package variables still run their initializers, in dependency order
// alongside the named ones.
var (
	_     = record("blank before its dependency", total)
	total = record("total", 10)
	_, _  = pair("blank pair")
	_     = record("blank after", total+1)
)

var log []string

func record(label string, v int) int {
	log = append(log, fmt.Sprintf("%s=%d", label, v))
	return v
}

func pair(label string) (int, string) {
	log = append(log, label)
	return 1, "x"
}

func main() {
	for i, entry := range log {
		fmt.Println(i, entry)
	}
	fmt.Println("total:", total)
}
