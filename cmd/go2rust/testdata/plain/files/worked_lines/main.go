package main

import (
	"bufio"
	"fmt"
	"os"
	"strings"
)

func tidy(line string) (string, bool) {
	line = strings.TrimSpace(line)
	switch {
	case line == "":
		return "", true
	case strings.HasPrefix(line, "--"):
		return "", true
	case strings.HasPrefix(line, "function"):
		return "local " + line, false
	default:
		return line, false
	}
}

func quoted(line string) string {
	if strings.HasSuffix(line, "\n") {
		line = ""
	}
	if strings.HasSuffix(line, ")") {
		line = line[1:]
	}
	return "<" + line + ">"
}

func shorter(line string) string {
	if len(line) > 5 {
		return line[:5]
	}
	return strings.TrimSpace(line)
}

func name(line string) string {
	known := "none"
	if strings.HasPrefix(line, "x") {
		known = line
	}
	return known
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
	kept := 0
	lines := bufio.NewScanner(file)
	for lines.Scan() {
		var skip bool
		line := lines.Text()
		before := strings.TrimSpace(line)
		line, skip = tidy(line)
		if skip {
			fmt.Println("skipped", before)
			continue
		}
		kept++
		short := shorter(line)
		fmt.Println(kept, line, len(line), short, name(before))
		line = "[" + line + "]"
		line += " " + short + "."
		fmt.Println(quoted(short), line)
	}
	fmt.Println(kept, "kept")
}
