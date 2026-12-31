package main

import (
	"bufio"
	"fmt"
	"os"
)

func show(label string, text string) {
	fmt.Println(label+text, len(text))
}

func main() {
	if len(os.Args) != 2 {
		fmt.Println("one file, please")
		return
	}
	file, err := os.Open(os.Args[1])
	if err != nil {
		text := "no file: "
		fmt.Println(text, err)
		return
	}
	defer file.Close()
	lines := bufio.NewScanner(file)
	for lines.Scan() {
		line := lines.Text()
		whole := line
		show("whole ", whole)
		show("again ", lines.Text())
		show("sum ", "<"+line+">"+lines.Text())
		fmt.Println(line, whole)
		if len(line) == 1 {
			break
		}
	}
	fmt.Println("done")
}
