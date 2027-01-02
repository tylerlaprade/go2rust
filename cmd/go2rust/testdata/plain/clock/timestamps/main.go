package main

import (
	"bufio"
	"example.org/p_timestamps/other"
	"log"
	"os"
)

func main() {
	log.SetPrefix("{app} ")
	other.Start()
	s := bufio.NewScanner(os.Stdin)
	for s.Scan() {
		log.Println(s.Text())
	}
	if len(os.Args) == 1 {
		log.Fatalln("missing")
	}
	if err := os.MkdirAll("output", 0755); err != nil {
		log.Fatal(err)
	}
	if err := os.WriteFile("output/note", []byte("test"), 0644); err != nil {
		log.Fatal(err)
	}
	log.Printf("wrote %s\n", "note")
}
