package main

import (
	"bufio"
	"fmt"
	"os"
)

func repeated(text string, times int) string {
	all := ""
	for range times {
		all += text
	}
	return all
}

func size() {
	file, err := os.Open("buffered.txt")
	if err != nil {
		fmt.Println(err)
		return
	}
	defer file.Close()
	total := 0
	lines := bufio.NewScanner(file)
	for lines.Scan() {
		total += len(lines.Text()) + 1
	}
	fmt.Println(total)
}

func flushed(line string, times int) {
	file, err := os.Create("buffered.txt")
	if err != nil {
		return
	}
	defer file.Close()
	w := bufio.NewWriter(file)
	defer w.Flush()
	for range times {
		_, err := w.WriteString(line + "\n")
		if err != nil {
			fmt.Println(err)
			break
		}
	}
	size()
}

func eachLine() {
	file, err := os.Create("buffered.txt")
	if err != nil {
		return
	}
	defer file.Close()
	defer os.Remove("buffered.txt")
	w := bufio.NewWriter(file)
	defer w.Flush()
	for i := range 3 {
		w.WriteString(repeated("x", i+1) + "\n")
		w.Flush()
		size()
	}
}

func main() {
	for _, times := range []int{0, 1, 409, 410, 1000} {
		flushed("nine char", times)
		size()
	}
	for _, long := range []int{4094, 4095, 4096, 9000} {
		flushed(repeated("y", long), 2)
		size()
	}
	os.Remove("buffered.txt")
	eachLine()
	size()
}
