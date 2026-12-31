package main

import (
	"fmt"
	"strings"
)

type note struct {
	title string
	pages int
}

func size(s string) int { return len(s) }

func keep(s string) int {
	all := []string{s, "end"}
	return len(all[0])
}

func made(s string) string { return " " + s + " " }

func bare(s string) string { return strings.TrimSpace(s) }

func main() {
	s := made("a b")
	t := strings.TrimSpace(s)
	s += "!"
	fmt.Println(t, "["+strings.TrimSpace(s)+"]", size(strings.TrimSpace(s)), keep(strings.TrimSpace(s)))
	s = strings.TrimSpace(s)
	s = s + strings.TrimSpace(s)
	s += strings.TrimSpace(made("c"))
	if strings.TrimSpace(s) == strings.TrimSpace(t) || strings.TrimSpace(made(t)) != t || strings.TrimSpace(t) < s {
		fmt.Println(strings.TrimSpace(strings.TrimSpace(made(s))), size(strings.TrimSpace(made(s))), len(strings.TrimSpace(made("d"))))
	}
	switch strings.TrimSpace(made("x")) {
	case "x":
		fmt.Printf("%s|%s\n", strings.TrimSpace(" y "), strings.TrimSpace(made("z")))
	}
	counts := map[string]int{}
	key := strings.TrimSpace(made("k"))
	counts[key]++
	words := []string{strings.TrimSpace(made("w"))}
	words = append(words, strings.TrimSpace(s))
	n := note{title: strings.TrimSpace(made("title"))}
	n.title += strings.TrimSpace(n.title)
	fmt.Println(counts["k"], counts[strings.TrimSpace(made("k"))], words[0], len(words), n.title, bare(" q "), strings.Contains(s, strings.TrimSpace(made("a"))))
}
