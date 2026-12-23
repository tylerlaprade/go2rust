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
	var values []int
	fmt.Println(values[len(os.Args)+4])
}
