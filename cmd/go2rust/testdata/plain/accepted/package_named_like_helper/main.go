package main

import (
	"path/filepath"

	"example.org/p_package_named_like_helper/folder"
	"example.org/p_package_named_like_helper/join"
)

func parent(p string) string {
	folder := filepath.Dir(p)
	return folder
}

func both(a, b string) string {
	join := filepath.Join(a, b)
	return join
}

func main() {
	folder.Show(parent("a/b"))
	join.Show(both("a", "b/../c"))
}
