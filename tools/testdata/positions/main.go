package main

import (
	"fmt"
	"log"
	"os"
	"path/filepath"
	"runtime"
)

func where() string {
	_, file, line, ok := runtime.Caller(1)
	return fmt.Sprint(filepath.Base(file), ":", line, " ", ok)
}

func main() {
	fmt.Println(where())
	log.New(os.Stdout, "", log.Lshortfile).Println("logged")
	recovering()
	var values []int
	fmt.Println(values[len(os.Args)+4])
}

func recovering() {
	defer func() {
		var pcs [8]uintptr
		fmt.Println("in defer", runtime.Callers(0, pcs[:]) > 0)
		recover()
	}()
	panic("caught")
}
