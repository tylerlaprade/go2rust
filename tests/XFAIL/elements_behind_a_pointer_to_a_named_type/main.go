package main

import "fmt"

type row [3]int
type rows [2]row
type grid []row
type table map[string]row

type holder struct {
	rows  *rows
	inner struct{ rows *rows }
}

type box[T any] [2]T

const (
	variable = 1
	place    = 2
	next     = 3
	value    = 4
)

var (
	nothing  *rows
	pointer  = new(rows)
	whole    rows
	list     = grid{{1, 2, 3}, {4, 5, 6}}
	lists    = &list
	twice    = &pointer
	held     holder
	heldBy   = &holder{rows: new(rows)}
	inList   = []*rows{new(rows), nil}
	inArray  [2]*rows
	inMap    = map[string]*rows{"a": new(rows)}
	boxed    = new(box[box[int]])
	pointers = new(box[*rows])
	entries  = &table{"one": {1, 2, 3}}
)

func say(name string, number int) int {
	fmt.Println(" ", name)
	return number
}

func try(name string, f func()) {
	defer func() {
		if r := recover(); r != nil {
			fmt.Println(name, r)
		}
	}()
	f()
	fmt.Println(name, "finished")
}

func pick(p *rows) *rows {
	fmt.Println("  picked")
	return p
}

func main() {
	try("write through nil", func() { nothing[say("i", 1)][say("j", 2)] = say("value", 3) })
	try("read through nil", func() { fmt.Println(nothing[say("i", 1)][say("j", 2)]) })
	try("add through nil", func() { nothing[say("i", 1)][say("j", 2)] += say("value", 3) })
	try("address through nil", func() { fmt.Println(&nothing[say("i", 1)]) })
	try("out of range", func() { pointer[say("i", 1)][say("j", 3)] = say("value", 3) })
	try("nil in a list", func() { inList[1][0][0] = 1 })
	try("nil in an array", func() { inArray[0][0][0] = 1 })
	try("nil in a map", func() { inMap["b"][0][0] = 1 })
	try("nil in a field", func() { held.rows[0][0] = 1 })

	pointer[1][2] = 7
	pointer[1][2] += 2
	pointer[1][0]++
	whole[0][1] = 5
	list[1][0] = 9
	(*lists)[0][2] = 8
	(*twice)[0][0] = 4
	(**twice)[0][1] = 6
	fmt.Println(*pointer, whole, list, pointer[1][2], (*twice)[1][2], len(pointer), len(pointer[0]))

	held.rows = pointer
	held.rows[0][2] = 11
	held.inner.rows = new(rows)
	held.inner.rows[1] = row{1, 2, 3}
	heldBy.rows[1][1] = held.rows[0][2] * 2
	fmt.Println(*held.rows, *held.inner.rows, *heldBy.rows)

	inList[0][0][0] = 1
	inArray[1] = inList[0]
	inArray[1][1][1] += inList[0][0][0] + 4
	inMap["a"][1] = inArray[1][1]
	inMap["a"][1][0]--
	fmt.Println(*inList[0], *inMap["a"], inMap["a"][1][0])

	boxed[1][0] = 3
	boxed[1][1] = boxed[1][0] + 1
	pointers[1] = pointer
	pointers[1][0][0] = 21
	fmt.Println(*boxed, pointers[1][0], pointer[0][0])

	(*entries)["two"] = row{4, 5, 6}
	fmt.Println((*entries)["one"][2], (*entries)["two"][1], (*entries)["three"][0], len(*entries))

	part := &pointer[1]
	part[0] = 100
	cell := &pointer[1][1]
	*cell = 200
	pointer[0], pointer[1] = pointer[1], pointer[0]
	fmt.Println(*part, *cell, *pointer)

	local := pointer
	pointer = new(rows)
	local[0][0] = 300
	fmt.Println(local[0], pointer[0], (*twice)[0])

	pick(local)[say("i", 0)][say("j", 1)] = say("value", 400)
	for i := range pointer {
		for j := range pointer[i] {
			pointer[i][j] = i*10 + j
		}
	}
	for i, r := range pointer {
		r[0] = -1
		fmt.Println(i, r, pointer[i][1:])
	}
	fmt.Println(*local, *pointer)

	pointer[variable][place] = next
	pointer[variable][variable] += value
	fmt.Println(pointer[variable])
}
