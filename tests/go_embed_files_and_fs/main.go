package main

import (
	"embed"
	"fmt"
	"io/fs"
	"strings"
)

//go:embed greeting.txt
var greeting string

//go:embed greeting.txt
var raw []byte

//go:embed static
var files embed.FS

//go:embed all:static
var everything embed.FS

//go:embed static/*.txt
var tops embed.FS

func main() {
	fmt.Print(greeting, len(raw), "\n")
	for _, fsys := range []embed.FS{files, everything, tops} {
		fs.WalkDir(fsys, ".", func(p string, d fs.DirEntry, err error) error {
			if err != nil {
				return err
			}
			if d.IsDir() {
				fmt.Print(p, "/ ")
				return nil
			}
			b, _ := fsys.ReadFile(p)
			fmt.Print(p, "=", strings.TrimSpace(string(b)), " ")
			return nil
		})
		fmt.Println()
	}
	_, err := files.Open("static/.hidden")
	fmt.Println(err)
}
