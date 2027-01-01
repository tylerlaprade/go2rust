package main

import (
	"log"
	"os"
	"path/filepath"
)

func main() {
	log.SetFlags(0)
	log.SetPrefix("save: ")

	text := os.Getenv("TEXT")
	log.Print(os.Getenv("TEXT"))
	log.Print("text ", text)
	log.Println(text, len(os.Args), os.Getenv("TARGET"))
	if text == "" {
		log.Fatalln("TEXT is not set")
	}
	path := os.Getenv("TARGET")
	if path == "" {
		log.Fatalf("TARGET is not set, TEXT is %s", text)
	}
	folder := filepath.Dir(path)
	log.Println(folder)

	if _, err := os.Lstat(folder); err != nil {
		if err := os.MkdirAll(folder, 0755); err != nil {
			log.Print(err)
			log.Println("no folder:", err)
			log.Fatal(err)
		}
	}
	if err := os.WriteFile(path, []byte(text), 0755); err != nil {
		log.Printf("{%s} %v\n", path, err)
		log.Fatal(err)
	}
	log.Printf("saved %s \n", path)
}
