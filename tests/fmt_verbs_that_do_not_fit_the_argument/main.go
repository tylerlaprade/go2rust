package main

import (
	"errors"
	"fmt"
)

type Celsius float64

type Level int

func main() {
	ready := true
	count := 3
	ratio := 0.25
	name := "go"
	var r rune = 'x'
	var b byte = 7
	temp := Celsius(21.5)
	lvl := Level(2)

	fmt.Printf("%d\n", ready)
	fmt.Printf("%s %s\n", count, ratio)
	fmt.Printf("%d|%f\n", name, name)
	fmt.Printf("%t %t\n", count, name)
	fmt.Printf("%s %d\n", r, r)
	fmt.Printf("%s %x\n", b, b)
	fmt.Printf("%d %s\n", temp, lvl)
	fmt.Printf("%5d|%-6s|\n", ready, count)
	fmt.Printf("%d %v %t\n", false, false, false)
	s := fmt.Sprintf("count=%s ok=%d", count, ready)
	fmt.Println(s)
	err := fmt.Errorf("wrap %d: %w", "id", errors.New("inner"))
	fmt.Println(err)
	fmt.Println(errors.Unwrap(err))
	fmt.Printf("%d %s\n", 'a', 3.5)
}
