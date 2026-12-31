package main

import "fmt"

type word struct {
	Text string `json:"‮"`
}

const title = "raw ‪ here"

func show(s string) {
	fmt.Println(s, len(s))
}

func main() {
	fmt.Println("a\u202eb", len("\u2066x\u2069"), '\u202d')
	show(title)
	show(`raw ⁨ text`)
	show("{\u202c}%d")
	for _, s := range [4]string{"\u202f", "\u2065", "\u200b\u00ad\u2060", "\u200d"} {
		show(s)
	}
	words := make(chan word)
	go func() {
		words <- word{"\u202ein a goroutine\u202c"}
	}()
	fmt.Printf("%v %+q %T\n", <-words, "\u2066", struct {
		A int `tag:"‮"`
	}{})
	defer func() { fmt.Println("recovered", recover()) }()
	defer panic("\u202epanic\u202c")
	n := 3
	fmt.Printf("%d\u202b{}%s\n", n, "\u2067")
	fmt.Println(title == "raw \u202a here")
}
