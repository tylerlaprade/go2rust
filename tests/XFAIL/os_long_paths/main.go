package main

import (
	"errors"
	"fmt"
	"io/fs"
	"os"
	"path/filepath"
	"strings"
)

func main() {
	home, err := os.Getwd()
	fmt.Println("home", err)
	root, err := os.MkdirTemp("", "long")
	fmt.Println("root", err)
	deep := root
	for _, c := range "abcdef" {
		deep = filepath.Join(deep, strings.Repeat(string(c), 60))
	}
	fmt.Println("make", os.MkdirAll(deep, 0o777))
	name := filepath.Join(deep, "file.txt")
	fmt.Println("write", os.WriteFile(name, []byte("deep"), 0o666))
	data, err := os.ReadFile(name)
	fmt.Println("read", string(data), err)
	_, err = os.Stat(filepath.Join(deep, "missing"))
	fmt.Println("missing", errors.Is(err, fs.ErrNotExist))

	top, err := filepath.EvalSymlinks(root)
	fmt.Println("resolve top", err)
	real, err := filepath.EvalSymlinks(deep)
	fmt.Println("resolve deep", len(real)-len(top), err)

	fmt.Println("enter", os.Chdir(deep))
	fmt.Println("write here", os.WriteFile("here.txt", []byte("here"), 0o666))
	wd, err := os.Getwd()
	fmt.Println("where", filepath.Base(wd), err)
	list, err := os.ReadDir(".")
	fmt.Println("list", list, err)
	fmt.Println("leave", os.Chdir(home))

	fmt.Println("remove", os.RemoveAll(root))
	_, err = os.Stat(root)
	fmt.Println("gone", errors.Is(err, fs.ErrNotExist))
}
