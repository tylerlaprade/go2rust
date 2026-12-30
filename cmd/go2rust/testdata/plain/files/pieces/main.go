package main

import (
	"bufio"
	"fmt"
	"os"
	"time"
)

const pause = 2 * time.Millisecond

func printBytes(s string) {
	if len(s) > 0 {
		first := s[:2]
		fmt.Print("[" + first + "]")
		fmt.Println("<" + s[2:] + ">")
	}
}
func main() {
	delay := -time.Second
	time.Sleep(delay)
	time.Sleep(0)
	if len(os.Args) < 2 {
		return
	}
	f, err := os.Open(os.Args[1])
	if err != nil {
		fmt.Println(err)
		return
	}
	defer f.Close()
	lines := bufio.NewScanner(f)
	for lines.Scan() {
		text := lines.Text()
		printBytes(text)
		time.Sleep(pause)
	}
	fmt.Scanln()
}
