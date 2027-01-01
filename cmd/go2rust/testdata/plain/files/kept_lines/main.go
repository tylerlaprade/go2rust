package main

import (
	"bufio"
	"fmt"
	"os"
	"strings"
)

func lastLine() string {
	file, err := os.Open(os.Args[1])
	if err != nil {
		return "not opened"
	}
	defer file.Close()
	last := ""
	lines := bufio.NewScanner(file)
	for lines.Scan() {
		last = lines.Text()
	}
	return last
}

func trimmed() {
	file, err := os.Open("trimmed")
	if err != nil {
		fmt.Println("not opened")
		return
	}
	defer file.Close()
	var all strings.Builder
	lines := bufio.NewScanner(file)
	for lines.Scan() {
		all.WriteString(lines.Text())
		all.WriteString(";")
	}
	fmt.Println(all.String())
}

func rows() {
	file, err := os.Open(os.Args[1])
	if err != nil {
		fmt.Println("not opened")
		return
	}
	defer file.Close()
	out, err := os.Create("trimmed")
	if err != nil {
		fmt.Println("not made")
		return
	}
	defer out.Close()
	lines := bufio.NewScanner(file)
	for lines.Scan() {
		line := lines.Text()
		row := "<" + line
		whole := row + ">"
		fmt.Println(whole, len(whole))
		if len(line) > 1 {
			fmt.Println(len(line[1:]))
		}
		out.WriteString(strings.TrimSpace(line) + "\n")
	}
}

func main() {
	if len(os.Args) < 2 {
		fmt.Println("no file")
		return
	}
	fmt.Println(lastLine())
	rows()
	trimmed()
}
