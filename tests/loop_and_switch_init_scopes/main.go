package main

import (
	"fmt"
	"strconv"
)

// A variable declared in the init of a for or switch belongs to that
// statement; a variable of the same name outside keeps its value after it,
// as regexp's extract relies on for its index.

func extract(s string) (n int, rest string) {
	i := 0
	for i < len(s) && s[i] != '}' {
		i++
	}
	n = 0
	for i := 0; i < 3; i++ {
		if i == 1 {
			break
		}
		n++
	}
	rest = s[i:]
	return
}

func last() int {
	i := 10
	for i := 0; i < 5; i++ {
	}
	for i, j := 0, 9; i < j; i, j = i+1, j-1 {
	}
	return i
}

func classify(m map[string]int) (int, error) {
	v := -1
	err := fmt.Errorf("outer")
	if v, ok := m["a"]; ok {
		fmt.Println("inner", v)
	}
	if v, err := strconv.Atoi("12"); err == nil {
		fmt.Println("parsed", v)
	}
	switch v := len(m); {
	case v > 0:
		fmt.Println("len", v)
	}
	switch err := fmt.Errorf("inner"); err.Error() {
	case "inner":
		fmt.Println("switched on", err)
	}
	return v, err
}

func main() {
	fmt.Println(extract("ab}cd"))
	fmt.Println(last())
	fmt.Println(classify(map[string]int{"a": 7}))
	total := 0
	for total := 100; total < 103; total++ {
		fmt.Print(total, " ")
	}
	fmt.Println(total)
}
