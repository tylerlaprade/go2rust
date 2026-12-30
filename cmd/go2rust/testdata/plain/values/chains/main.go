package main

import "fmt"

func main() {
	type Link struct{ first, last, blank string }
	link := Link{first: "a", last: "b"}
	result := link.first + "-" + link.last
	if link.last != "" {
		result = result + " + " + link.last
	}
	msg := "note"
	fmt.Println(msg, result, link.blank)
	again := msg + ":" + msg
	again = again + again
	for i := 0; i < 2; i++ {
		fmt.Println(again+"!", again)
	}
}
