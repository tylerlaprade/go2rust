// Every defined map type prints as fmt prints it, wherever it is: as a
// struct field, as another map's value, in an interface or on its own.
// Its values can be structs with a String method, defined maps, defined
// slices or struct{}, and its keys structs. A nil map value prints as map[].
package main

import "fmt"

type Value struct{ n int }

func (v Value) String() string { return fmt.Sprintf("v%d", v.n) }

type Key struct{ x, y int }

type Tags []string

type Section map[string]Value
type Sections map[string]Section
type Index map[string]Tags
type ByKey map[Key]int
type Sets map[string]struct{}
type Handlers map[string]func() int

type Config struct {
	Sections Sections
	Index    Index
	ByKey    ByKey
	Sets     Sets
	Handlers Handlers
	Named    map[string]Section
}

func main() {
	c := Config{
		Sections: Sections{"z": {"y": {2}, "w": {3}}, "nil": nil},
		Index:    Index{"k": {"p", "q"}, "nil": nil},
		ByKey:    ByKey{{2, 1}: 3, {1, 9}: 4},
		Sets:     Sets{"s": {}, "t": {}},
		Named:    map[string]Section{"a": {"x": {1}}, "b": nil},
	}
	fmt.Println(c)
	fmt.Printf("%v|%v|%v\n", c.Sections, c.Index, c.ByKey)
	fmt.Println(Section{"y": {2}}, len(c.Named))
	var s Sections
	fmt.Println(s, Sections{"e": nil}, len(s))
	var x any = c.Index
	fmt.Println(x)
	all := []Sections{c.Sections, nil}
	fmt.Println(all)
	byName := map[string]ByKey{"one": {{0, 0}: 1}}
	fmt.Println(byName)
	c.Handlers = Handlers{"f": func() int { return 7 }}
	fmt.Println(c.Handlers["f"](), len(c.Handlers))

	// The same with a goroutine, so every value is behind a lock.
	done := make(chan string)
	go func() { done <- fmt.Sprint(c.Sections, Index{"g": {"h"}}) }()
	fmt.Println(<-done)
}
