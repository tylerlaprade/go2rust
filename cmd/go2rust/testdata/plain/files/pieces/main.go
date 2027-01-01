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

func gaps(s string) {
	if s[:0] == "" {
		fmt.Print("empty ")
	}
	if s[1:] != "" {
		fmt.Print("more ")
	}
	if s+s[:0] == "" || s+"." != "" {
		fmt.Print("joined ")
	}
	fmt.Println(s[:1] == "", s+s != "")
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
		if len(text) > 0 {
			gaps(text)
		}
		time.Sleep(pause)
	}
	fmt.Scanln()
}
