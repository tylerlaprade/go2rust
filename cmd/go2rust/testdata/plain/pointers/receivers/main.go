package main

import "fmt"

type tally struct {
	name  string
	count uint8
}

func newTally(name string) *tally {
	t := tally{name: name}
	t.add(1)
	return &t
}

func blank() *tally { return &tally{} }

func (t *tally) add(by uint8) { t.count += by }

func (t *tally) twice(by uint8) {
	t.add(by)
	t.add(by)
}

func (t *tally) total() uint8 { return t.count }

func (t tally) renamed(name string) tally {
	t.name = name
	return t
}

func rename(t *tally, name string) { t.name = name }

func reset(t *tally) { *t = tally{"reset", 9} }

func show(t *tally) { fmt.Println(t.name, t.total()) }

func main() {
	t := newTally("first")
	show(t)
	t.twice(20)
	rename(t, "second")
	show(t)
	other := t.renamed("other")
	other.add(1)
	show(&other)
	show(t)
	local := tally{name: "third", count: 254}
	local.twice(1)
	show(&local)
	before := *t
	reset(t)
	fmt.Println(before.name, before.count, t.name, t.count, blank().total())
}
