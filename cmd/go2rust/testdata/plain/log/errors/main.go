package main

import (
	"bufio"
	"log"
	"os"
)

func main() {
	log.SetFlags(0)
	log.SetPrefix("first: ")
	log.SetPrefix("lines: ")
	if len(os.Args) != 2 {
		log.Fatalf("%d files, not one", len(os.Args)-1)
	}
	file, err := os.Open(os.Args[1])
	if err != nil {
		log.Print(err)
		log.Print(1, err)
		log.Println("again", err, 2)
		log.Printf("%d {今}: %v", 1, err)
		log.Fatal(err)
	}
	defer file.Close()
	lines := bufio.NewScanner(file)
	for lines.Scan() {
		line := lines.Text()
		log.Print(line)
		log.Println(line, len(line))
		log.Printf("<%s>\n", line)
		log.Print("its text is ", line)
	}
	if err := lines.Err(); err != nil {
		log.Fatalln("stopped:", err)
	}
}
