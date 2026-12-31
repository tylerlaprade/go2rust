package main

import (
	"fmt"
	"strconv"
	"strings"
)

type address struct {
	street string
	number int
}

type person struct {
	name  string
	age   int
	home  address
	marks [2]string
}

func (p person) label() string {
	return p.name + " of " + p.home.line()
}

func (a address) line() string {
	return a.street + " " + strconv.Itoa(a.number)
}

func (p person) older(years int) person {
	p.age += years
	p.name += " older"
	return p
}

func (p person) same(other person) bool {
	return p.name == other.name && other.age == p.age && p.marks[1] == other.marks[1]
}

func kind(n int) string {
	switch {
	case n > 9:
		return "many"
	case n > 0:
		return few()
	}
	return ""
}

func few() string {
	return "few"
}

func describe(p person, before, after string) string {
	if before == after || before == "" || after > before {
		return before + p.name + after
	}
	return after + strings.TrimSpace(before) + p.marks[0]
}

func outer(s string, n int) {
	inner(s, n)
	inner(s+"?", len(s))
}

func inner(s string, n int) {
	for i, c := range s {
		if i < n && c == 'a' {
			fmt.Print("a at ", s, "; ")
		}
	}
	fmt.Println(s, n)
}

func shout(s string) string {
	s += "!"
	return s
}

func pick(names map[string]string, key string) string {
	switch key {
	case "none":
		return "nothing"
	}
	return names[key] + key
}

func first(words [2]string, n int) string {
	return words[n] + words[0]
}

func starts(s, with string) bool {
	return strings.HasPrefix(s, with) || strings.Contains(s, with+"!")
}

func main() {
	p := person{name: "ann", age: 3, home: address{"main", 5}, marks: [2]string{"x", "y"}}
	q := p.older(2)
	fmt.Println(p.label(), p.age, q.label(), q.age, p.same(q), p.same(p))
	fmt.Println(describe(p, p.name, q.name), describe(q, "", kind(3)), describe(p.older(1), " z ", "b"))
	word := shout("banana")
	outer(word, 2)
	outer(word, 9)
	outer(kind(10), 1)
	fmt.Println(word, shout(word), shout(kind(1)))
	names := map[string]string{"a": "apple"}
	fmt.Println(pick(names, "a"), pick(names, word), pick(names, "none"), pick(names, names["a"]))
	fmt.Println(first(p.marks, 1), first([2]string{"m", "n"}, 0), starts("12", "1"), starts(word, "a"), starts(word, "b"))
	text := kind(1)
	text += kind(20) + kind(0)
	fmt.Println(text, kind(1) == "few", kind(1) == text, len(kind(30)), kind(5)+strconv.Itoa(5))
	people := []person{p, q}
	for i, who := range people {
		fmt.Println(i, who.label(), people[1-i].same(who), describe(who, who.name, people[i].name))
	}
	fmt.Printf("%s|%6s|%-6s|\n", kind(2), kind(2), shout("b"))
}
