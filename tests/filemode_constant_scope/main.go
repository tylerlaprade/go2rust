package main

import (
	"fmt"
	"os"
)

const Mode_dir = 8
const ModeDir = 9

func main() { fmt.Println(Mode_dir, ModeDir, os.ModeDir.Type() == os.ModeDir) }
