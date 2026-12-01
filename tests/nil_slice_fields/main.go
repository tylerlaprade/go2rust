// A struct's slice field that was never set, or set to nil, prints as []
// like any nil slice, through Println, Printf, Sprint and %+v, and reads as
// nil and empty everywhere else (#466).
package main

import (
	"fmt"
	"strings"
)

type Task struct {
	ID   int
	Tags []string
	Nums []int
}

func show(xs []string) string { return fmt.Sprint(len(xs), xs) }

func main() {
	var a Task
	b := Task{ID: 2}
	c := Task{3, nil, nil}
	d := Task{ID: 4, Tags: nil}
	e := Task{5, []string{"x"}, []int{1}}
	e.Tags = nil
	fmt.Println(a.Tags, b.Tags, c.Tags, d.Tags, e.Tags, e.Nums)
	fmt.Printf("%v|%v|%d|%q\n", a.Tags, (b.Tags), a.Nums, c.Tags)
	fmt.Println(fmt.Sprint(a.Nums), fmt.Sprintf("<%v>", d.Tags))

	p := &Task{ID: 6}
	fmt.Println(p.Tags, len(p.Tags), cap(p.Nums), p.Tags == nil)
	ts := []*Task{{ID: 7}, &e}
	for _, t := range ts {
		fmt.Printf("%d:%v ", t.ID, t.Tags)
	}
	fmt.Println()
	ws := []Task{{ID: 8}}
	fmt.Println(ws[0].Tags, ws[0].Nums)

	for i, t := range a.Tags {
		fmt.Println("never", i, t)
	}
	x := a.Tags
	fmt.Println(x == nil, show(a.Tags), strings.Join(a.Tags, ","), a.Nums[:0])
	a.Tags = append(a.Tags, "q")
	fmt.Println(a.Tags, len(a.Tags))
	fmt.Printf("%v %+v\n", b, b)
}
