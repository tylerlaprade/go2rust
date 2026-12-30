package main

import (
	"bufio"
	"fmt"
	"os"
)

func main() {
	if len(os.Args) < 2 {
		fmt.Println("need path")
		return
	}
	path := os.Args[1]
	f, err := os.Open(path)
	if err != nil {
		fmt.Println("input:", err)
		return
	}
	defer f.Close()
	lines := bufio.NewScanner(f)
	for lines.Scan() {
		data := lines.Text()
		fmt.Println(len(data), data)
	}
	fmt.Println("done")
}
