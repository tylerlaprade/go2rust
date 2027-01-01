package main

import (
	"fmt"
	"os"
	"path/filepath"
)

func target() string {
	return os.Getenv("TARGET")
}

func main() {
	text := os.Getenv("TEXT")
	if text == "" {
		fmt.Fprintln(os.Stderr, "TEXT is not set")
		os.Exit(1)
	}
	path := target()
	folder := filepath.Dir(path)
	fmt.Println(path, "|", folder, "|", text == "plain", text != "é")

	if _, err := os.Lstat(folder); err != nil {
		fmt.Println("no folder")
		if err := os.MkdirAll(folder, 0750); err != nil {
			fmt.Fprintln(os.Stderr, err)
			os.Exit(2)
		}
	}
	if err := os.WriteFile(path, []byte(text), 0755); err != nil {
		fmt.Fprintln(os.Stderr, err)
		os.Exit(3)
	}
	if err := os.WriteFile("fixed.txt", []byte("as it is\n"), 0444); err != nil {
		fmt.Fprintln(os.Stderr, err)
	}
	if err := os.WriteFile("fixed.txt", []byte("again"), 0644); err != nil {
		fmt.Println("it can't be written again")
	}
	fmt.Printf("saved %s\n", path)
}
