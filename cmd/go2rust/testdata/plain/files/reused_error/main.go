package main

import (
	"bufio"
	"fmt"
	"os"
	"strconv"
)

func numbers(a, b string) {
	n, err := strconv.Atoi(a)
	if err != nil {
		fmt.Println("first:", err)
	}
	m, err := strconv.Atoi(b)
	if err != nil {
		fmt.Println("second:", err)
		return
	}
	fmt.Println(n + m)
}

func main() {
	numbers("1", "2")
	numbers("x", "2")
	numbers("x", "y")
	if len(os.Args) != 2 {
		return
	}
	in, err := os.Open(os.Args[1])
	if err != nil {
		fmt.Println("not opened:", err)
		return
	}
	defer in.Close()
	lines := bufio.NewScanner(in)
	out, err := os.Create("copy")
	if err != nil {
		fmt.Println("not made:", err)
		return
	}
	defer out.Close()
	w := bufio.NewWriter(out)
	w.WriteString("start\n")
	if err != nil {
		fmt.Println("never printed:", err)
		return
	}
	for lines.Scan() {
		_, err := w.WriteString(lines.Text() + "\n")
		if err != nil {
			fmt.Println("not written:", err)
			return
		}
	}
	err = w.Flush()
	if err != nil {
		fmt.Println("not flushed:", err)
	}
	another, err := os.Create("no such/folder")
	if err != nil {
		fmt.Println("no other:", err)
		return
	}
	defer another.Close()
	fmt.Println("never")
}
