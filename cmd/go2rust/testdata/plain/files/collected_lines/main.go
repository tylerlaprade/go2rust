package main

import (
	"bufio"
	"fmt"
	"os"
	"strings"
)

func process(line string) (string, bool) {
	line = strings.TrimSpace(line)
	if line == "" {
		return "", true
	}
	return line, false
}

func framed(line string) string {
	var out strings.Builder
	out.WriteString("<")
	out.WriteString(line)
	out.WriteByte('>')
	return out.String()
}

func main() {
	if len(os.Args) < 2 {
		fmt.Println("need path")
		return
	}
	file, err := os.Open(os.Args[1])
	if err != nil {
		fmt.Println("input:", err)
		return
	}
	defer file.Close()
	lines := bufio.NewScanner(file)
	var all strings.Builder
	for lines.Scan() {
		var skip bool
		line := lines.Text()
		line, skip = process(line)
		if skip {
			continue
		}
		all.WriteString(framed(line) + " ")
	}
	text := all.String()
	all.Reset()
	fmt.Println(len(text), text, all.String())
}
