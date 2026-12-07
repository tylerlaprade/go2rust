// A func literal whose parameter is named as a range variable of the loop
// around it: inside the literal the name is the parameter, a struct, a
// string, an int or a pointer, or its named result, and the range variable
// is untouched.
package main

import (
	"fmt"
	"sort"
	"strings"
)

type User struct {
	Name string
	Age  int
}

type Team struct {
	Name   string
	Scores []int
}

func apply(u User, f func(User) string) string { return f(u) }

func main() {
	users := []User{{"ann", 30}, {"bob", 12}}
	for _, u := range users {
		fmt.Println(apply(u, func(u User) string { return u.Name + "!" }))
	}
	for i, u := range users {
		older := func(u User) User { u.Age += i; return u }
		fmt.Println(older(u).Age, u.Age)
	}
	teams := []Team{{"red", []int{3, 1, 2}}, {"blue", []int{9, 7}}}
	for i, t := range teams {
		sort.Slice(t.Scores, func(i, j int) bool { return t.Scores[i] < t.Scores[j] })
		fmt.Println(i, t.Name, t.Scores)
	}
	fmt.Println(teams)
	for _, n := range []int{4, 5} {
		double := func() (n int) {
			n = 2
			n *= 10
			return
		}
		fmt.Println(double(), n)
	}
	for _, s := range []string{"x", "y"} {
		up := func(s string) string { return strings.ToUpper(s) + s }
		fmt.Println(up(s+s), s)
	}
	for _, p := range []*User{{"cy", 5}} {
		rename := func(p *User, name string) { p.Name = name }
		other := &User{"di", 7}
		rename(other, "dee")
		fmt.Println(p.Name, other.Name)
	}
}
