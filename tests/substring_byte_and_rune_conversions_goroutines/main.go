package main

import (
	"fmt"
	"strings"
)

type Text string

type header struct{ raw string }

func checksum(b []byte) int {
	sum := 0
	for _, c := range b {
		sum += int(c)
	}
	return sum
}

func main() {
	line := "GET /index.html HTTP/1.1"
	method := []byte(line[:3])
	path := []byte(line[4:15])
	fmt.Println(string(method), string(path), len(path), checksum([]byte(line[4:])))

	greeting := "héllo, 世界"
	runes := []rune(greeting[7:])
	fmt.Println(len(runes), string(runes), []rune(greeting[:3]))

	var t Text = "abcdef"
	fmt.Println([]byte(t[2:4]), []rune(t[:2]))

	h := header{raw: "Content-Type: text/plain"}
	i := strings.IndexByte(h.raw, ':')
	key := []byte(h.raw[:i])
	for j := range key {
		if key[j] >= 'A' && key[j] <= 'Z' {
			key[j] += 'a' - 'A'
		}
	}
	fmt.Println(string(key), h.raw[:i], strings.TrimSpace(h.raw[i+1:]))

	words := strings.Fields("alpha beta gamma")
	firsts := make(chan []rune, len(words))
	for _, w := range words {
		go func() { firsts <- []rune(w[:1]) }()
	}
	var initials []rune
	for range words {
		initials = append(initials, <-firsts...)
	}
	fmt.Println(len(initials), strings.ContainsRune(string(initials), 'b'))
}
