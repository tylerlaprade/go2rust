package main

import (
	"bufio"
	"fmt"
	"os"
)

func main() {
	file, err := os.Open(os.Args[1])
	if err != nil {
		fmt.Println(err)
		return
	}
	defer file.Close()
	lines := bufio.NewScanner(file)
	n := 0
	for lines.Scan() {
		n += len(lines.Text())
		if n > 3 {
			break
		}
	}
	fmt.Println(n)
	if err := lines.Err(); err != nil {
		fmt.Println("stopped:", err)
	} else {
		fmt.Println("no error")
	}
}
