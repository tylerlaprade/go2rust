package main

import (
	"bufio"
	"fmt"
	"os"
)

func fixed() {
	file, err := os.Open("no such/file 今")
	if err != nil {
		fmt.Printf("fixed: %v\n", err)
		fmt.Fprintf(os.Stderr, "%d%% {%v}", 5, err)
		fmt.Fprintln(os.Stderr)
		return
	}
	defer file.Close()
	lines := bufio.NewScanner(file)
	for lines.Scan() {
		fmt.Println(lines.Text())
	}
}

func main() {
	fixed()
	if len(os.Args) != 2 {
		fmt.Fprintln(os.Stderr, "one file, please")
		os.Exit(2)
	}
	file, err := os.Open(os.Args[1])
	if err != nil {
		fmt.Printf("%d {今}: %v|%5d|\n", 1, err, 2)
		fmt.Fprintf(os.Stderr, "open failed: %v\n", err)
		fmt.Fprintln(os.Stderr, "again", err)
		os.Exit(1)
	}
	defer file.Close()
	lines := bufio.NewScanner(file)
	for lines.Scan() {
		line := lines.Text()
		fmt.Printf("<%s>\n", line)
		fmt.Fprintf(os.Stderr, "%s;", line)
	}
}
