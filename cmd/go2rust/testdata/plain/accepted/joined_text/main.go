package main

import (
	"fmt"
	"strconv"
)

type label struct {
	name string
	note string
}

func mark(s string) string {
	fmt.Println("marking", s)
	return s + "!"
}

func size(s string) int {
	fmt.Println("measuring", s)
	return len(s)
}

func main() {
	text := "start"
	other := mark("other")
	text += " fixed"
	text = text + " again"
	text += other
	text += other + " and " + other
	text += text
	text += mark(text)
	fmt.Println(text, other)

	for i := 0; i < 3; i++ {
		text = "row"
		text += " " + strconv.Itoa(i) + ": {" + other + "}"
		text = text + strconv.Itoa(-i)
		fmt.Println(text + " of " + strconv.Itoa(3))
	}

	l := label{name: mark("name"), note: "note"}
	l.name += l.note
	l.name += l.name
	l.note = l.note + "%d" + strconv.Itoa(len(l.name))
	fmt.Println(l.name, l.note)
	joined := l.name + mark("c") + strconv.Itoa(size("four"))
	fmt.Println(joined, l.name)

	words := []string{"a", "b"}
	for i := range words {
		words[i] += other
		words[i] += strconv.Itoa(i) + "."
		words[0] += "-"
	}
	fmt.Println(words[0], words[1])

	fmt.Printf("[%12s] [%-12s] [%s]\n", "n"+strconv.Itoa(7), "m"+strconv.Itoa(size("xy")), "k"+strconv.Itoa(5))
	empty := "" + strconv.Itoa(0) + ""
	fmt.Println(empty == "0", len("ab"+strconv.Itoa(10)))
	fmt.Println(size("one"), mark("two")+strconv.Itoa(size("three")))
}
