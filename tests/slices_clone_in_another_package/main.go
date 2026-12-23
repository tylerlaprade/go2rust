package main

import (
	"fmt"

	"slices_clone_in_another_package/lib"
)

func main() {
	dict := []byte{1, 2, 3}
	names := []string{"a", "b"}
	w := lib.New(dict, names)
	dict[0] = 9
	names[1] = "z"
	copied := w.Names()
	copied[0] = "changed"
	fmt.Println(w.Dict(), w.Names(), copied)

	empty := lib.New(nil, nil)
	fmt.Println(empty.Dict() == nil, len(empty.Names()))

	window := dict[1:]
	shared := lib.New(window, nil)
	window[0] = 7
	fmt.Println(shared.Dict(), dict)
}
