package main

import "fmt"

type badge struct {
	name  string
	count int
}

func (b *badge) bump() { b.count++ }

func rename(b *badge, name string) { b.name = name }

func main() {
	all := []badge{{"a", 1}, {"b", 2}}
	for i := range all {
		all[i].bump()
	}
	for i := 0; i < len(all); i++ {
		rename(&all[i], fmt.Sprintf("%s%d", all[i].name, i))
	}
	for i := range all {
		fmt.Println(all[i].name, all[i].count)
	}
	rows := [][]int{{1, 2}, {3}}
	for i := range rows {
		rows[i][0] *= 10
	}
	rows[1] = []int{5, 6, 7}
	fmt.Println(rows[0][0], rows[1][2], len(rows[1]))
}
