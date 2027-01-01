package main

import (
	"bufio"
	"fmt"
	"os"
	"path/filepath"
)

const inputName = "in.txt"

func home() string {
	program, err := os.Executable()
	if err != nil {
		panic(err)
	}
	return filepath.Dir(program)
}

func input() string {
	return filepath.Join(home(), inputName)
}

func above() string {
	folder := filepath.Dir(home())
	return filepath.Join(folder, "no such", "今.txt")
}

func top() string {
	near := filepath.Dir(filepath.Dir(filepath.Dir(filepath.Dir(filepath.Dir(home())))))
	middle := filepath.Dir(filepath.Dir(filepath.Dir(filepath.Dir(filepath.Dir(near)))))
	far := filepath.Dir(filepath.Dir(filepath.Dir(filepath.Dir(filepath.Dir(middle)))))
	return filepath.Dir(filepath.Dir(filepath.Dir(filepath.Dir(filepath.Dir(far)))))
}

func write() {
	file, err := os.Create(input())
	if err != nil {
		fmt.Println(err)
		return
	}
	defer file.Close()
	file.WriteString("beside the program\n")
}

func read(when string) {
	path := input()
	file, err := os.Open(path)
	if err != nil {
		fmt.Println(when, err)
		return
	}
	defer file.Close()
	lines := bufio.NewScanner(file)
	for lines.Scan() {
		fmt.Printf("%s %s: %s\n", when, path, lines.Text())
	}
}

func folder() {
	file, err := os.Open(home())
	if err != nil {
		fmt.Fprintf(os.Stderr, "failed to open %s: %v\n", home(), err)
		return
	}
	defer file.Close()
	lines := bufio.NewScanner(file)
	for lines.Scan() {
		fmt.Println(lines.Text())
	}
	if err := lines.Err(); err != nil {
		fmt.Fprintf(os.Stderr, "failed to read %s: %v\n", home(), err)
	}
}

func lost() {
	file, err := os.Open(above())
	if err != nil {
		fmt.Fprintf(os.Stderr, "failed to open %s: %v\n", above(), err)
		return
	}
	defer file.Close()
	fmt.Println("found", above())
}

func counted() {
	count := 1
	func() { count++ }()
	fmt.Println(count, home())
}

func still() {
	program, err := os.Executable()
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Println("still", program)
}

func main() {
	program, err := os.Executable()
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Println(program, "in", home())
	write()
	read("before")
	os.Remove(input())
	read("after")
	folder()
	lost()
	counted()
	other := above()
	if err := os.Remove(other); err != nil {
		fmt.Println(err)
	}
	if err := os.Remove(program); err != nil {
		fmt.Println(err)
	}
	still()
	fmt.Println(top(), filepath.Join(top(), "in.txt"))
}
