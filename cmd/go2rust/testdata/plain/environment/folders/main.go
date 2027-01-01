package main

import (
	"bufio"
	"fmt"
	"os"
)

func main() {
	path := os.Getenv("TARGET")
	if _, err := os.Lstat(path); err != nil {
		fmt.Println("nothing at", path)
	}
	if err := os.MkdirAll(path, 0711); err != nil {
		fmt.Println(err)
	}
	if _, err := os.Lstat(path); err != nil {
		fmt.Println("still nothing at", path)
	}
	if err := os.MkdirAll("fixed/./under//it/", os.ModePerm); err != nil {
		fmt.Println("no fixed folders")
	}
	os.MkdirAll("input/below", 0700)
	file, err := os.Create(path)
	if err != nil {
		fmt.Println(err)
		return
	}
	defer file.Close()
	w := bufio.NewWriter(file)
	defer w.Flush()
	w.WriteString("made\n")
}
