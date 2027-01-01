package main

import (
	"errors"
	"fmt"
	"log"
	"strings"

	"example.org/p_lines/shop"
)

const (
	greeting = "good morning"
	farewell = "good night\n"
)

func count(names []string) int {
	log.Print("counting ", len(names))
	return len(names)
}

func report(what string) {
	log.Print(what)
	log.Println(what)
	log.Printf("%s", what)
	log.Printf("<%s>", what)
	log.Print("it says ", what)
}

func main() {
	log.SetPrefix("shop {1}: ")
	log.SetFlags(0)
	n, ok := 3, true
	err := errors.New("no bread\n")
	log.Print()
	log.Print("")
	log.Print("\n")
	log.Print("\n\n")
	log.Println()
	log.Println("")
	log.Println("open\n")
	log.Printf("")
	log.Printf("open\n")
	log.Printf("%d%% of {%5d|%-6s|%t}\n", 50, n, "今夜", ok)
	log.Printf("%d\n\n", n)
	log.Printf("%s%s", "a\n", "")
	log.Printf("%s%d", "a\n", n)
	log.Print(n, ok, n)
	log.Print(n, "apples", n, n, "pears", "plums", ok)
	log.Print("no", err, n, err)
	log.Print(err, n)
	log.Print(err)
	log.Println(err)
	log.Println(n, err, "twice", "over")
	log.Printf("%v", err)
	log.Printf("%-12s", "wide")
	log.Print(greeting)
	log.Print(farewell)
	log.Println(farewell)
	log.Print(greeting, ", ", farewell)
	for _, what := range []string{"", "\n", "tea", "tea\n", "tea\n\n", "a\nb"} {
		report(what)
		report(what + "\n")
		log.Print(what + "\n")
		log.Print("a\n", what)
		log.Print(strings.TrimSpace(what))
	}
	fmt.Print("names: ")
	log.Println(count([]string{"a", "b"}), shop.Open("corner"))
	fmt.Println(n)
	for i := 0; i < 2; i++ {
		if i == 1 {
			log.Fatalln("closed", i)
		}
	}
}
