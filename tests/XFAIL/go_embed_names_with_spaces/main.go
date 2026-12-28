package main

import (
	"embed"
	"fmt"
	"io/fs"
)

//go:embed data "one file.txt"
var files embed.FS

//go:embed "one file.txt"
var text string

//go:embed "data/odd name/a b.txt"
var bytes []byte

func main() {
	fs.WalkDir(files, ".", func(path string, entry fs.DirEntry, err error) error {
		if err != nil || entry.IsDir() {
			fmt.Printf("%q %v\n", path, err)
			return nil
		}
		held, err := files.ReadFile(path)
		fmt.Printf("%q %q %v\n", path, held, err)
		return nil
	})
	fmt.Printf("%q %q\n", text, bytes)
}
