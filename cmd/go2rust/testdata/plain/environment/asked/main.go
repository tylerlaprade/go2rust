package main

import (
	"fmt"
	"os"
)

func opened() {
	file, err := os.Open(os.Args[1])
	if err != nil {
		fmt.Println("it doesn't open")
		return
	}
	defer file.Close()
	found, failed := file.Stat()
	if failed != nil {
		fmt.Println("it opens and says nothing")
		return
	}
	if found.IsDir() {
		fmt.Println("an open folder")
		return
	}
	fmt.Println("an open file of", found.Size())
}

func main() {
	if _, err := os.Stat(os.Args[1]); err == nil {
		fmt.Println("there")
	} else {
		fmt.Println("not there")
	}
	if _, err := os.Stat(os.Args[1]); err != nil {
		fmt.Println("missing")
	}
	if _, err := os.Lstat(os.Args[1]); err == nil {
		fmt.Println("something has that name")
	}
	opened()
	info, err := os.Stat(os.Args[1])
	if err != nil {
		fmt.Println("nothing to describe")
		return
	}
	if info.IsDir() {
		fmt.Println("a folder")
		return
	}
	half := info.Size()/2 + 1
	fmt.Println("a file of", info.Size(), half, info.Size() < 3)
}
