package main

import "fmt"

type Box struct{ words []string }
type Person struct {
	name string
	tags []string
}

func show(words []string, box *Box) {
	box.words[0] = "new"
	fmt.Println("list", words[0])
}

func look(p Person, all []Person) {
	all[0].name = "new"
	all[0].tags[0] = "new"
	fmt.Println("record", p.name, p.tags[0])
}

func count(seen map[string]int, add func()) {
	add()
	fmt.Println("map", seen["a"])
}

func main() {
	box := &Box{[]string{"old"}}
	show(box.words, box)
	people := []Person{{"old", []string{"old"}}}
	look(people[0], people)
	seen := map[string]int{"a": 1}
	count(seen, func() { seen["a"]++ })
}
