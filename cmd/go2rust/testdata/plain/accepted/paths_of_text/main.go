package main

import (
	"fmt"
	"path/filepath"
)

func beside(path, name string) string {
	return filepath.Join(filepath.Dir(path), name)
}

func join(a, b string) string {
	return a + "+" + b
}

func main() {
	parts := []string{"", "/", "\\", "..", "./", ":", "a:", "é", "??", "\\\\.\\", "unc/"}
	for _, first := range parts {
		for _, second := range parts {
			for _, third := range parts {
				path := first + second + third
				fmt.Println(path, "|", filepath.Dir(path), "|", filepath.Join(first, second, third))
			}
		}
	}
	for _, path := range []string{"./:/../b", "./:/..", "bb:/../b", "..:/../a", "./a:/.."} {
		fmt.Println(path, filepath.Join(path), filepath.Dir(path+"/"))
	}
	fmt.Println(beside("notes/today.txt", "../old//x"), join("a", "b"))
	saved := filepath.Join("data", "", "a.txt")
	saved += ".old"
	fmt.Println(saved, len(saved), saved == "data/a.txt.old")
}
