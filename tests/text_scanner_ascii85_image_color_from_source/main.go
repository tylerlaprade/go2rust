package main

import (
	"container/list"
	"encoding/ascii85"
	"fmt"
	"image/color"
	"sort"
	"strings"
	"text/scanner"
	"unicode/utf8"
)

func main() {
	r := strings.NewReplacer("<", "&lt;", ">", "&gt;", "a", "A")
	fmt.Println(r.Replace("<a href> banana </a>"))

	var s scanner.Scanner
	s.Init(strings.NewReader("x := 3.5 + foo(\"str\") // comment"))
	s.Filename = "ex"
	for tok := s.Scan(); tok != scanner.EOF; tok = s.Scan() {
		fmt.Printf("%s:%s ", scanner.TokenString(tok), s.TokenText())
	}
	fmt.Println()

	buf := make([]byte, ascii85.MaxEncodedLen(5))
	n := ascii85.Encode(buf, []byte("hello"))
	fmt.Println(string(buf[:n]))

	c := color.RGBA{255, 128, 0, 255}
	rr, g, b, a := c.RGBA()
	gray := color.GrayModel.Convert(c).(color.Gray)
	fmt.Println(rr, g, b, a, gray.Y)

	l := list.New()
	l.PushBack(1)
	l.PushFront(0)
	l.PushBack(2)
	for e := l.Front(); e != nil; e = e.Next() {
		fmt.Print(e.Value, " ")
	}
	fmt.Println(l.Len())

	xs := []int{1, 3, 5, 7, 9}
	fmt.Println(sort.SearchInts(xs, 6), sort.Search(len(xs), func(i int) bool { return xs[i] >= 7 }))
	fmt.Println(utf8.RuneCountInString("héllo"), utf8.ValidString("ok"), utf8.RuneLen('世'))
}
