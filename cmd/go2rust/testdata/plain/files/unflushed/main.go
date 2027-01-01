package main

import (
	"bufio"
	"fmt"
	"os"
)

func long() string {
	all := ""
	for range 5000 {
		all += "z"
	}
	return all
}

func lost(times int) {
	file, err := os.Create("unflushed.txt")
	if err != nil {
		return
	}
	defer file.Close()
	w := bufio.NewWriter(file)
	for i := range times {
		w.WriteString(fmt.Sprintf("line %d\n", i))
	}
}

func full() {
	file, err := os.Create("/dev/full")
	if err != nil {
		fmt.Println(err)
		return
	}
	defer file.Close()
	w := bufio.NewWriter(file)
	for _, text := range []string{"held", long(), "after", ""} {
		if _, err := w.WriteString(text); err != nil {
			fmt.Println(len(text), err)
		}
	}
	if err := w.Flush(); err != nil {
		fmt.Println(err)
	}
}

func main() {
	for _, times := range []int{3, 600} {
		lost(times)
		text, err := os.ReadFile("unflushed.txt")
		if err != nil {
			return
		}
		fmt.Println(len(text))
	}
	os.Remove("unflushed.txt")
	full()
}
