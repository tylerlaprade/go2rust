package main

import (
	"fmt"
	"log"
	"os"
	"strings"
)

func label(n string) string { return " shelf " + n + "\n" }

func main() {
	log.SetFlags(0)
	defer fmt.Println("still printed")
	if len(os.Args) > 1 {
		log.Panicf("%s", strings.TrimSpace(label("b")+"\n"))
	}
	log.Panic(strings.TrimSpace(label("a")))
}
