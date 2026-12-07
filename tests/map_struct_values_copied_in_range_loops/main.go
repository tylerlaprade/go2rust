// The value variable of a range over a map of structs or arrays copied
// into a variable of its own, r := room, then changed: the copy changes and
// the map's value doesn't.
package main

import (
	"fmt"
	"sort"
)

type Room struct {
	index int
	name  string
	exits [4]int
}

var rooms = map[int]Room{
	11: {name: "hall", exits: [4]int{12}},
	12: {name: "den", exits: [4]int{11, 13}},
}

func main() {
	var nodes []Room
	for idx, room := range rooms {
		r := room
		r.index = idx
		r.exits[3] = idx
		nodes = append(nodes, r)
	}
	sort.Slice(nodes, func(i, j int) bool { return nodes[i].index < nodes[j].index })
	fmt.Println(nodes)
	fmt.Println(rooms[11], rooms[12])

	grid := map[string][3]int{"a": {1, 2, 3}}
	for k, row := range grid {
		cp := row
		cp[0] = 100
		fmt.Println(k, row, cp)
	}
	byName := map[string]Room{}
	for _, room := range rooms {
		copied := room
		copied.name += "!"
		byName[room.name] = copied
	}
	fmt.Println(byName["hall"].name, byName["den"].exits, rooms[12].name)
}
