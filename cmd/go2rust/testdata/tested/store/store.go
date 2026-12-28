package store

import "fmt"

var log = say("var log")

func init() { say("init store.go") }

type Item struct{ secret int }

var made int

func New(n int) *Item {
	made++
	return &Item{n}
}

func (i *Item) Value() int { return i.secret }

func Made() int { return made }

func say(s string) string {
	fmt.Println("start:", s)
	return s
}
