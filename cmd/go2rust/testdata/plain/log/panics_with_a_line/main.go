package main

import (
	"log"
	"os"
)

func main() {
	log.SetFlags(0)
	what := "out of tea\n"
	switch len(os.Args) {
	case 1:
		log.Panicln("out of", 2, what)
	case 2:
		log.Panic(what)
	default:
		log.Panic("out of tea")
	}
}
