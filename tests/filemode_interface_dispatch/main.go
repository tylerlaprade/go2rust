package main

import (
	"fmt"
	"os"
)

type typer interface{ Type() os.FileMode }

func kind(t typer) os.FileMode { return t.Type() }
func main()                    { fmt.Println(kind(os.ModeDir|0644) == os.ModeDir) }
