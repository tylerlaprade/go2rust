package main

import "fmt"

type Bag struct{ Items []int }

func try(name string, f func()) {
	defer func() { fmt.Println(name, "recovered:", recover()) }()
	f()
}

func main() {
	var bag any = Bag{}
	empty := map[any]int{}
	try("increment", func() { empty[bag]++ })
	try("add", func() { empty[bag] += 2 })
	try("divide", func() { empty[bag] /= 2 })
	fmt.Println(len(empty))

	var none map[string]int
	try("nil increment", func() { none["a"]++ })
	try("nil add", func() { none["a"] += 2 })

	counts := map[string]int{"a": 1}
	grow := func() int {
		for i := range 100 {
			counts[fmt.Sprint("k", i)] = i
		}
		counts["a"] = 40
		return 2
	}
	counts["a"] += grow()
	fmt.Println(counts["a"], len(counts))

	zero := 0
	try("divide by zero", func() { counts["new"] /= zero })
	_, found := counts["new"]
	fmt.Println(found)
	shift := -1
	try("negative shift", func() { counts["shifted"] <<= shift })
	_, found = counts["shifted"]
	fmt.Println(found)

	words := map[string]string{}
	for _, w := range []string{"go", "to", "rust"} {
		words["all"] += w
		words["all"] += "-" + w
	}
	fmt.Println(words["all"])

	small := map[int]uint8{1: 250}
	small[1] += 10
	small[2]--
	fmt.Println(small)
}
