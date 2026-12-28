package main

import (
	"fmt"
	"syscall"
)

func main() { fmt.Println(syscall.CLONE_NEWNS) }
