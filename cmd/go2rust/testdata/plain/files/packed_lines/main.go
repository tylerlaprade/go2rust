package main

import (
	"bufio"
	"fmt"
	"os"
	"strings"
)

func pack(line string) (string, bool) {
	line = strings.TrimSpace(line)
	switch {
	case line == "":
		return "", true
	case strings.HasPrefix(line, "#"):
		return "", true
	case strings.HasPrefix(line, "x"):
		return "many " + line, false
	default:
		return line, false
	}
}

func unchanged(line string) string {
	return line
}

func main() {
	if len(os.Args) < 2 {
		fmt.Println("nothing to pack")
		return
	}
	in, err := os.Open(os.Args[1])
	if err != nil {
		fmt.Println("not opened:", err)
		return
	}
	defer in.Close()

	scanner := bufio.NewScanner(in)
	var packed strings.Builder
	for scanner.Scan() {
		var skip bool
		line := scanner.Text()
		line, skip = pack(line)
		if skip {
			continue
		}
		line = unchanged(line)
		packed.WriteString(line + " ")
	}

	if err := scanner.Err(); err != nil {
		fmt.Println("not read:", err)
	}

	text := packed.String()
	out, err := os.Create("packed")
	if err != nil {
		fmt.Println("not made:", err)
		return
	}
	defer out.Close()

	writer := bufio.NewWriter(out)

	writer.WriteString(text)
	if err != nil {
		fmt.Println("never printed:", err)
		return
	}

	err = writer.Flush()
	if err != nil {
		fmt.Println("not flushed:", err)
	}

	fmt.Println("packed", len(text))
	show()
}

func show() {
	file, err := os.Open("packed")
	if err != nil {
		fmt.Println(err)
		return
	}
	defer file.Close()
	lines := bufio.NewScanner(file)
	for lines.Scan() {
		fmt.Println(lines.Text())
	}
	if lines.Err() != nil {
		fmt.Println("too long to show")
	}
}
