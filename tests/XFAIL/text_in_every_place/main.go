package main

import (
	"errors"
	"fmt"
	"strings"
)

type Color string

const Red Color = "red"

const greeting = "hello"

type Label[T any] string

type Pair[T any] struct {
	Name  string
	Value T
}

type Card struct {
	Title string
	Shade Color
}

var title = "a \"quoted\" title\\"

func pick[T any](a, b T, first bool) T {
	if first {
		return a
	}
	return b
}

func join[S ~string](a S) S {
	return a + "!"
}

func same[S ~string](a S) bool {
	return a == "x" || "y" == a || a < "b"
}

func name(n int) (text string, shade Color) {
	switch n {
	case 0:
		return "zero", "white"
	case 1:
		text = "one"
		shade = "blue"
		return
	}
	return greeting, Red
}

func kind(s string, c Color) string {
	switch s {
	case "a", "b":
		return "letter"
	case "", greeting:
		return "known"
	}
	switch c {
	case "red":
		return "warm"
	case "blue", "green":
		return "cold"
	}
	return "other"
}

func count(texts ...string) int { return len(texts) }

func main() {
	s := "x"
	var c Color = "blue"
	fmt.Println(s == "x", "x" == s, s != "y", "y" != s, s < "y", "y" < s, s >= "x", "z" > s, s <= "")
	fmt.Println(c == "blue", "red" == c, c != Red, c < "c", "a" <= c)
	fmt.Println(s+"y", "w"+s, "a"+s+"b"+s+"c")
	fmt.Printf("%q %q\n", s+"\xff\x00", "\xfe"+s)
	fmt.Println(c+"ish", "dark "+c, "very "+c+"ish", string(c)+"!")
	s += "tail"
	c += "-gray"
	s += string(c) + "."
	fmt.Println(s, c)

	m := map[string]string{"a": "1", "b": "2"}
	m["a"] += "0"
	m["c"] = "3"
	m["d"] += "new"
	delete(m, "b")
	fmt.Println(m, m["a"] == "10", m["nothing"] == "")
	shades := map[Color]int{"red": 1, Red + "der": 2}
	shades["blue"]++
	fmt.Println(shades, shades["red"])

	var anything any = "x"
	fmt.Println(anything == "x", "y" == anything, anything == Color("x"))
	anything = "text"
	list := []any{"one", 2, Color("three")}
	fmt.Println(anything, list)

	fmt.Println(pick("first", "second", true), pick[any]("first", 2, true), pick("a", s, false))
	fmt.Println(join("a"), join(c), join[Color]("b"), same("x"), same(Color("y")), same("c"))
	fmt.Println(min("b", "a"), max(s, "a"), min(c, "z"))
	p := Pair[string]{"name", "value"}
	q := Pair[any]{Name: "name", Value: "value"}
	var l Label[int] = "label"
	l += "s"
	fmt.Println(p, q, l, l == "labels")

	cards := []Card{{"one", "red"}, {Title: "two"}, {Title: "three", Shade: "blue"}}
	cards[1].Shade = "green"
	cards[1].Title += " more"
	cards = append(cards, Card{Title: "four"})
	fmt.Println(cards, cards[0].Shade == "red", cards[2].Title != "three")
	arr := [3]string{2: "last", 0: "first"}
	arr[1] = "middle"
	fmt.Printf("%q %d\n", arr, count("a", "b", "c"))
	fmt.Println(append([]string{}, "a", "b"), append([]byte("a"), "bc"...), len("four"), "index"[2], "slice"[1:3])

	ch := make(chan string, 2)
	ch <- "sent"
	ch <- s
	fmt.Println(<-ch == "sent", <-ch)
	f := func(a string, b Color) (string, error) {
		if a == "" {
			return "", errors.New("empty")
		}
		return a + string(b), nil
	}
	fmt.Println(f("", "red"))
	fmt.Println(f("un", "red"))
	a, b := "left", "right"
	a, b = b, "new "+a
	fmt.Println(a, b, title, title == "a \"quoted\" title\\")
	for n := range 3 {
		text, shade := name(n)
		fmt.Println(text, shade, kind(text, shade))
	}
	fmt.Println(kind("a", ""), kind("", ""), kind("z", "green"), kind("z", "none"))
	ptr := &s
	*ptr = "through"
	*ptr += " a pointer"
	fmt.Println(*ptr == "through a pointer", strings.Contains(*ptr, "pointer"), strings.ReplaceAll("a.b.c", ".", "-"))
	defer func() { fmt.Println("recovered", recover() == "gone") }()
	panic("gone")
}
