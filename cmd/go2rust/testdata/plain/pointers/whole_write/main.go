package main

import "fmt"

type place struct {
	row  int
	name string
}

type route struct {
	from, to *place
}

func main() {
	home := &place{1, "home"}
	out := route{home, home}
	back := route{&place{1, "home"}, home}
	*out.from = place{2, "away"}
	fmt.Println(home.row, home.name, out.to.name, back.to.row, back.from.name)
	fmt.Println(out.from == back.to, back.from == home)
	copied := *home
	home.name = "moved"
	fmt.Println(copied.name, out.from.name, back.to.name)
}
