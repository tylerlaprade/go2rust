package main

import "fmt"

func main() {
	lines := make([][2]int, 2)
	line := &lines[1]
	line[0] = 4
	(*line)[1] = line[0] + 1
	fmt.Println(line[0], lines[1], lines[0])
}
