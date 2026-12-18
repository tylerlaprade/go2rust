package main

var names = map[string]int{"a": 1, "b": 2}

func main() {
	names["c"] = 3
	sum := 0
	for _, v := range names {
		sum += v
	}
	delete(names, "a")
	println(len(names), sum, names["b"], names["zz"])
}
