package main

import "fmt"

type point struct {
	x, y int
	name string
}

func sign(n int) string {
	switch {
	case n < 0:
		return "below"
	case n == 0:
		return "zero"
	default:
		return "above"
	}
}

func first(n int) int {
	for {
		if n%7 == 0 {
			return n
		}
		n++
	}
}

func either(b bool) int {
	if b {
		return 1
	} else {
		return 2
	}
}

func main() {
	fmt.Println(sign(-3), sign(0), sign(4), first(30), either(true), either(false))
	numbers, texts, points := [3]int{}, [2]string{}, [2]point{}
	numbers[1], texts[0], points[1].y = 4, "a", 5
	fmt.Println(numbers[0], numbers[1], texts[0], len(texts[1]), points[0].x, points[1].y)
	numbers = [3]int{}
	texts = [2]string{}
	points = [2]point{}
	fmt.Println(numbers[1], texts[0], points[1].y, points[1].name == "")
	sparse := [4]int{2: 7}
	names := [3]string{1: "b"}
	fmt.Println(sparse[2], sparse[3], names[1], names[2] == "")
	var list, other []int
	var words []string
	list = append(list, 1)
	words = append(words, "w")
	fmt.Println(len(list), len(other), words[0])
	s := "héy"
	for i := range s {
		fmt.Println(i)
	}
	for _, r := range s {
		fmt.Println(r)
	}
	for i, r := range s + "!" {
		fmt.Println(i, r)
	}
}
