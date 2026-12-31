package main

import (
	"bufio"
	"fmt"
	"os"
)

func count(times int) {
	file, err := os.Open(".")
	if err != nil {
		return
	}
	defer file.Close()
	lines := bufio.NewScanner(file)
	n := 0
	for lines.Scan() {
		n++
	}
	if lines.Err() != nil {
		fmt.Println("no lines", times)
	}
	fmt.Println(n)
}

func show() bool {
	file, err := os.Open(os.Args[1])
	if err != nil {
		fmt.Println(err)
		return false
	}
	defer file.Close()
	lines := bufio.NewScanner(file)
	for lines.Scan() {
		line := lines.Text()
		if len(line) == 0 {
			continue
		}
		fmt.Println(len(line), line[:1])
	}
	if err := lines.Err(); err != nil {
		fmt.Println("stopped:", err)
		fmt.Fprintln(os.Stderr, "stopped:", err)
		return false
	}
	return true
}

func main() {
	count(2)
	if show() {
		fmt.Println("read it all")
	}
}
