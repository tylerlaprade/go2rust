package main

import (
	"fmt"
	"os"
)

func main() {
	fmt.Println(os.ModePerm)
	fmt.Printf("%v\n", os.ModeDir|0754)
}
