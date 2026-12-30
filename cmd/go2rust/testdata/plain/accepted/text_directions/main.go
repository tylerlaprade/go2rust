package main

import "fmt"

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
	n := 3
	fmt.Printf("%d\u202b{}%s\n", n, "\u2067")
	fmt.Println(title == "raw \u202a here")
}
