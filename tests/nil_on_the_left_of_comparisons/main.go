package main

import (
	"errors"
	"fmt"
)

var cache []string
var lookup = map[string]int{}
var filled = []int{1}
var current *int

type Node struct{ Next *Node }

func find(fail bool) error {
	if fail {
		return errors.New("missing")
	}
	return nil
}

func main() {
	fmt.Println(nil == cache, nil != cache, nil != lookup, nil != filled, nil == current)
	local := []int{}
	var m map[int]bool
	var fn func()
	var ch chan int
	var any interface{}
	n := &Node{}
	fmt.Println(nil == local, nil == m, nil == fn, nil == ch, nil == any, nil == n.Next)
	if err := find(true); nil != err {
		fmt.Println("error:", err)
	}
	if err := find(false); nil == err {
		fmt.Println("ok")
	}
	cache = append(cache, "x")
	fmt.Println(nil == cache, cache == nil)
}
