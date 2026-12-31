package main

import (
	"bufio"
	"fmt"
	"os"
)

func echo() {
	lines := bufio.NewScanner(os.Stdin)
	for lines.Scan() {
		line := lines.Text()
		fmt.Printf("got %s\n", line)
		if len(line) == 4 {
			break
		}
	}
	if err := lines.Err(); err != nil {
		fmt.Fprintf(os.Stderr, "failed to read: %v\n", err)
	} else {
		fmt.Println("no error")
	}
}

func main() {
	fmt.Print("lines? ")
	echo()
}
