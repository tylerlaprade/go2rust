package main

import (
	"bufio"
	"fmt"
	"os"
	"strconv"
	"strings"
)

func ask(prompt string) int {
	reader := bufio.NewReader(os.Stdin)
	for tries := 0; tries < 3; tries++ {
		fmt.Print(prompt)
		input, _ := reader.ReadString('\n')
		input = strings.TrimSpace(input)
		if n, err := strconv.Atoi(input); err == nil {
			return n
		}
		fmt.Println("not a number")
	}
	return -1
}

func main() {
	first := bufio.NewReader(os.Stdin)
	line, _ := first.ReadString('\n')
	fmt.Println(line == "", line == "a\n", strings.HasPrefix(line, "a"), strings.HasSuffix(line, "\n"))
	fmt.Println(ask("one? "), ask("two? "))
	first.ReadString('\n')
	line, _ = first.ReadString('\n')
	fmt.Println(strings.TrimSpace(line) == "stop", strings.Contains(line, "0"))
	if n, err := strconv.Atoi(strings.TrimSpace(line)); err == nil {
		fmt.Println("then", n)
	}
	lines, ended := 0, 0
	for {
		rest, _ := first.ReadString('\n')
		if rest == "" {
			break
		}
		lines++
		if strings.HasSuffix(rest, "\n") {
			ended++
		}
	}
	fmt.Println(lines, ended, ask("last? "))
}
