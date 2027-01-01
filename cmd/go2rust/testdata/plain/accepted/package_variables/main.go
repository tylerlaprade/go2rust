package main

import (
	"fmt"

	"example.org/p_package_variables/conf"
)

type person struct {
	name string
	age  int
}

var names = []string{"ann", "bob"}

var (
	primes = []int{2, 3, 5}
	ages   = map[string]int{"ann": 30, "bob": 40}
	days   = [3]string{"mon", "tue", "wed"}
	table  = [2][3]int{{1, 2, 3}, {4, 5, 6}}
	sparse = [5]int{1: 7, 3: 9}
	people = []person{
		{"cat", 5},
		{name: "dan", age: 6},
	}
	boss  = person{"eve", 50}
	grid  = [][]int{{1, 2}, {3}}
	rates = []float64{1.5, -2, 3}
	cold  = -40
	sum2  = (1 + 2) * (3 + 4)
	marks = []string{")", "a\"("}
	byID  = map[int]string{1: "one"}
)

type LazyLock struct{ n int }

func total(list []int) int {
	sum := 0
	for _, n := range list {
		sum += n
	}
	return sum
}

func (p person) label() string { return p.name + "!" }

func show(p person) { fmt.Println(p.name, p.age) }

func look(m map[string]int, k string) int { return m[k] }

func first(d [3]string) string { return d[0] }

func main() {
	for _, name := range names {
		fmt.Println(name, len(name))
	}
	for i, name := range names {
		fmt.Println(i, name)
	}
	for i := range names {
		fmt.Println(names[i])
	}
	for _, p := range primes {
		fmt.Println(p)
	}
	for i, p := range primes {
		fmt.Println(i+p, primes[i])
	}
	sum := 0
	for _, v := range ages {
		sum += v
	}
	for k := range ages {
		sum += len(k)
	}
	for k, v := range ages {
		sum += len(k) * v
	}
	age, ok := ages["ann"]
	fmt.Println(sum, age, ok, ages["zed"], len(ages), look(ages, "bob"))
	for i, d := range days {
		fmt.Println(i, d)
	}
	week := days
	week[0] = "sun"
	fmt.Println(week[0], days[0], len(days), first(days))
	row := table[1]
	row[0] = 9
	fmt.Println(row[0], table[1][0], sparse[1], sparse[2], sparse[3])
	for _, p := range people {
		fmt.Println(p.name, p.age)
	}
	p := people[1]
	p.age++
	fmt.Println(p.age, people[1].age, people[0].label())
	show(boss)
	show(people[0])
	b := boss
	b.name += "?"
	fmt.Println(b.name, boss.name, boss.label(), boss.age)
	for _, r := range grid {
		fmt.Println(len(r), total(r))
	}
	fmt.Println(grid[0][1], byID[1], total(primes), names[1] == "bob", names[0]+"x")
	fmt.Println(rates[1] < 0, rates[2] > 2.5, cold, sum2, marks[0], marks[1], LazyLock{1}.n)
	n := names[0]
	n += "y"
	fmt.Println(n, conf.Names[1], len(conf.Names), conf.Origin.X)
	for _, c := range conf.Names {
		fmt.Println(c)
	}
	o := conf.Origin
	o.X = 8
	fmt.Println(o.X, conf.Origin.X, o == conf.Origin)
}
