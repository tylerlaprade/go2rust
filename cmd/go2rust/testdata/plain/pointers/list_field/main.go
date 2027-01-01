package main

import "fmt"

type tally struct {
	name  string
	count uint8
	seen  []string
}

func newTally(name string) *tally {
	t := tally{name: name}
	t.add("start")
	return &t
}

func (t *tally) add(word string) {
	t.seen = append(t.seen, word)
	t.count++
}

func (t *tally) last() string { return t.seen[len(t.seen)-1] }

func rename(t *tally, name string) { t.name = name }

func show(t *tally) { fmt.Println(t.name, t.count, t.last()) }

func main() {
	t := newTally("first")
	show(t)
	t.add("middle")
	rename(t, "second")
	show(t)
	local := tally{name: "third", count: 254}
	local.add("one")
	local.add("two")
	show(&local)
	fmt.Println(len(local.seen), local.count)
}
