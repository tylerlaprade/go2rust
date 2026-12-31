package main

import (
	"errors"
	"fmt"
	"strings"
)

const maxSize = 3
const HTTPPort, _spare = 8080, 7

type orderLine struct {
	ItemID, unitPrice int
	Type              string
	match             bool
}

type URLKind int

const (
	kindNone URLKind = iota
	KindAPI
)

var ErrTooBig = errors.New("too big")

func (o orderLine) TotalPrice() int { return o.ItemID * o.unitPrice }

func (o orderLine) Match() bool { return o.match }

func checkSize(maxSize int) error {
	if maxSize > HTTPPort {
		return ErrTooBig
	}
	return nil
}

func nextID(userID int) (newID int, isEven bool) {
	newID = userID + 1
	isEven = newID%2 == 0
	return newID, isEven
}

func countUserIDs(userIDs []int) int {
	totalSum := 0
	for loopIndex, eachID := range userIDs {
		userIDs := loopIndex * 10
		totalSum += eachID + userIDs
	}
	return totalSum + len(userIDs)
}

func kindName(k URLKind) string {
	switch k {
	case kindNone:
		return "none"
	case KindAPI:
		return "API"
	}
	return "?"
}

func main() {
	firstLine := orderLine{ItemID: 2, unitPrice: 5, Type: "big", match: true}
	fmt.Println(firstLine.TotalPrice(), firstLine.Type, firstLine.Match(), maxSize, _spare)
	newID, isEven := nextID(7)
	fmt.Printf("%d %t %v\n", newID, isEven, checkSize(newID))
	{
		newID := newID * 2
		newID++
		fmt.Println(newID, checkSize(newID*1000))
	}
	fmt.Println(newID, countUserIDs([]int{4, 5, 6}))
	fn, move, impl := 1, "Move", true
	fmt.Println(fn, strings.ToUpper(move), impl)
	line, line1, tag1 := 1, 2, 3
	switch newID + line {
	case line1:
		fmt.Println("line")
	case tag1, 9:
		fmt.Println("tag")
	}
	fmt.Println(kindName(kindNone), kindName(KindAPI), kindName(5))
outerLoop:
	for rowIndex := 0; rowIndex < 3; rowIndex++ {
		for colIndex := 0; colIndex < 3; colIndex++ {
			if colIndex == rowIndex {
				continue outerLoop
			}
			fmt.Println(rowIndex, colIndex)
		}
	}
}
