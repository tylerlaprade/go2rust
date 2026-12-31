package main

import (
	"bufio"
	"fmt"
	"os"
)

func save(name string) {
	file, err := os.Create("saved")
	if err != nil {
		fmt.Println("not saved:", err)
		return
	}
	defer file.Close()
	file.WriteString("name: " + name + "\n")
	if _, err := file.WriteString(name); err != nil {
		fmt.Println("not written:", err)
	}
	if err := os.Remove("saved"); err != nil {
		fmt.Println("still open:", err)
	}
	file.WriteString("\nafter\n")
}

func copied() {
	from, err := os.Open("input")
	if err != nil {
		return
	}
	defer from.Close()
	to, failed := os.Create("copy")
	if failed != nil {
		return
	}
	defer to.Close()
	lines := bufio.NewScanner(from)
	for lines.Scan() {
		line := lines.Text()
		_, err := to.WriteString("> " + line + "\r\n")
		if err != nil {
			fmt.Println("not copied:", err)
			break
		}
		to.WriteString(line)
	}
	os.Remove("input")
}

func removed() {
	os.Remove("nothing")
	if err := os.Remove("no such/file"); err != nil {
		fmt.Println(err)
	}
	if err := os.Remove("empty"); err != nil {
		fmt.Println(err)
	}
	err := os.Remove("empty")
	if err != nil {
		fmt.Println("gone:", err)
	}
	if err := os.Remove("."); err != nil {
		fmt.Println("folder", err)
	}
}

func main() {
	save("今 λ")
	copied()
	removed()
	if len(os.Args) != 2 {
		return
	}
	file, err := os.Create(os.Args[1])
	if err != nil {
		fmt.Printf("%v\n", err)
		if err := os.Remove(os.Args[1]); err != nil {
			fmt.Println("and", err)
		}
		os.Exit(1)
	}
	defer file.Close()
	if _, err := file.WriteString("new"); err != nil {
		fmt.Fprintln(os.Stderr, err)
	}
}
