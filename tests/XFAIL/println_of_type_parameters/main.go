// println of a value whose type is a type parameter prints it as it
// prints a value of the type argument, by its kind.
package main

type myfloat float64

func show[T any](label string, v T) {
	println(label, v)
}

func pair[K comparable, V any](k K, v V) {
	print(k, "=", v, "\n")
}

func main() {
	show("int", 6)
	show("int8", int8(-3))
	show("uint16", uint16(65535))
	show("bool", true)
	show("string", "text")
	show("named", myfloat(1.5))
	show("complex", complex64(1-2i))
	var p *int
	show("nil pointer", p)
	var s []int
	show("nil slice", s)
	var m map[string]int
	show("nil map", m)
	pair("x", 2.5)
	pair(7, "seven")
}
